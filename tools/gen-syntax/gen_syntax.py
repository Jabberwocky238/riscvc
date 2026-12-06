import sys, collections, os
src, out = sys.argv[1], sys.argv[2]
paths = {
 'M':'crate::feature::M','Atomic':'crate::feature::Atomic','Float':'crate::feature::Float','Double':'crate::feature::Double',
 'Zicsr':'crate::feature::Zicsr','Zmmul':'crate::feature::Zmmul',
 'XTheadBa':'crate::feature::xthead::ba::XTheadBa','XTheadBb':'crate::feature::xthead::bb::XTheadBb','XTheadBs':'crate::feature::xthead::bs::XTheadBs',
 'XTheadCmo':'crate::feature::xthead::cmo::XTheadCmo','XTheadCondMov':'crate::feature::xthead::condmov::XTheadCondMov',
 'XTheadFMemIdx':'crate::feature::xthead::fmemidx::XTheadFMemIdx','XTheadMac':'crate::feature::xthead::mac::XTheadMac',
 'XTheadMemIdx':'crate::feature::xthead::memidx::XTheadMemIdx','XTheadMemPair':'crate::feature::xthead::mempair::XTheadMemPair',
 'XTheadSync':'crate::feature::xthead::sync::XTheadSync',
}
tables = collections.OrderedDict()
for line in open(src):
    ty, ns, kind, m = line.rstrip('\n').split('\t')[:4]
    t = tables.setdefault(ty, {'ns': ns, 'ops': []})
    if (m, kind) not in [(x, k) for x, k in t['ops']] and m not in [x for x, _ in t['ops']]:
        t['ops'].append((m, kind))
def camel(m):
    return ''.join(p[:1].upper() + p[1:] for p in m.replace('.', '_').split('_') if p) + 'Op'
mods = []
for ty, t in tables.items():
    ns = t['ns']; path = paths[ty]
    names = [camel(m) for m, _ in t['ops']]
    assert len(set(names)) == len(names), (ty, names)
    dial = ns[:1].upper() + ns[1:] + 'Dialect'
    L = []
    L.append(f'//! `{ns}` 方言的语法：内置扩展 [`{ty}`]({path}) 的每条指令（及参数全是整数寄存器的伪指令）一个 op，只有通用形式。')
    L.append('//! 操作数、结果个数不在这里定（任意个）：下降时 [`Lowering::custom`](crate::plugin::Lowering::custom) 照收，选指令由扩展模块按格式查。')
    L.append('//!')
    L.append('//! ⚠ 由脚本照表的助记符逐个写出：表里加了指令，这里照样加一个 op 并注册。')
    L.append('use super::Syntax;')
    L.append('use mlircontext::{Type, ValueId};')
    L.append('use mlirformat::{Dialect as _, Dialects, mlir};')
    L.append('')
    L.append(f'#[mlir::dialect("{ns}")]')
    L.append(f'struct {dial};')
    L.append('')
    L.append(f'impl Syntax for {path} {{')
    L.append('    fn register(dialects: &mut Dialects) {')
    L.append(f'        let mut d = {dial}::default();')
    for n in names:
        L.append(f'        d.register_op::<{n}>();')
    L.append('        dialects.add(d);')
    L.append('    }')
    L.append('}')
    for (m, kind), n in zip(t['ops'], names):
        L.append('')
        L.append(f'/// `{m}`' + ('（伪指令）' if kind == 'pseudo' else ''))
        L.append(f'#[mlir::op("{ns}.{m}", generic_only)]')
        L.append(f'struct {n} {{')
        L.append('    args: Vec<ValueId>,')
        L.append('    res: Vec<Type<\'static>>,')
        L.append('}')
    open(os.path.join(out, f'{ns}.rs'), 'w').write('\n'.join(L) + '\n')
    mods.append(ns)
print(' '.join(mods))
