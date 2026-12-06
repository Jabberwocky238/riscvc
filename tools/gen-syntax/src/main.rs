use riscvc::ext::Semantics;
use riscvc::feature::xthead::{ba::XTheadBa, bb::XTheadBb, bs::XTheadBs, cmo::XTheadCmo, condmov::XTheadCondMov, fmemidx::XTheadFMemIdx, mac::XTheadMac, memidx::XTheadMemIdx, mempair::XTheadMemPair, sync::XTheadSync};
use riscvc::feature::*;
use riscvc::isa::Table;
fn dump<T: Semantics>(ty: &str) {
    let ns = T::ALL[0].ext().to_string();
    for i in T::ALL { println!("{ty}\t{ns}\tinst\t{}", i.name()); }
    for (pat, exp) in T::PSEUDOS {
        let mut it = pat.splitn(2, char::is_whitespace);
        let m = it.next().unwrap();
        let params: Vec<&str> = it.next().unwrap_or("").split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
        if params.iter().all(|p| p.ends_with(":x")) { println!("{ty}\t{ns}\tpseudo\t{m}\t{}", exp.lines().count()); }
    }
}
fn main() {
    dump::<M>("M"); dump::<Atomic>("Atomic"); dump::<Float>("Float"); dump::<Double>("Double"); dump::<Zicsr>("Zicsr"); dump::<Zmmul>("Zmmul");
    dump::<XTheadBa>("XTheadBa"); dump::<XTheadBb>("XTheadBb"); dump::<XTheadBs>("XTheadBs"); dump::<XTheadCmo>("XTheadCmo"); dump::<XTheadCondMov>("XTheadCondMov");
    dump::<XTheadFMemIdx>("XTheadFMemIdx"); dump::<XTheadMac>("XTheadMac"); dump::<XTheadMemIdx>("XTheadMemIdx"); dump::<XTheadMemPair>("XTheadMemPair"); dump::<XTheadSync>("XTheadSync");
}
