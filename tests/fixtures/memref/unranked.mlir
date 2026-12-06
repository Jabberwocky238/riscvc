// 无秩 memref：作实参（rank / dim / 转回有秩）、reinterpret_cast、reshape、C 接口包装
module attributes {llvm.data_layout = "e-m:e-p:32:32-i64:64-n32-S128"} {
  func.func @sum_unranked(%u: memref<*xi32>) -> i32 attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %z = arith.constant 0 : i32
    %n = memref.dim %u, %c0 : memref<*xi32>
    %m = memref.cast %u : memref<*xi32> to memref<?xi32>
    %s = scf.for %i = %c0 to %n step %c1 iter_args(%acc = %z) -> (i32) {
      %x = memref.load %m[%i] : memref<?xi32>
      %a = arith.addi %acc, %x : i32
      scf.yield %a : i32
    }
    %rank = memref.rank %u : memref<*xi32>
    %rk = arith.index_cast %rank : index to i32
    %c1000 = arith.constant 1000 : i32
    %t = arith.muli %rk, %c1000 : i32
    %r = arith.addi %s, %t : i32
    return %r : i32
  }

  func.func @entry_unranked(%k: i32) -> i32 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c2 = arith.constant 2 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    %buf = memref.alloca() : memref<8xi32>
    scf.for %i = %c0 to %c8 step %c1 {
      %ii = arith.index_cast %i : index to i32
      %v = arith.muli %ii, %k : i32
      %w = arith.addi %v, %ii : i32
      memref.store %w, %buf[%i] : memref<8xi32>
    }
    %u = memref.cast %buf : memref<8xi32> to memref<*xi32>
    %s = call @sum_unranked(%u) : (memref<*xi32>) -> i32
    %r2 = memref.reinterpret_cast %u to offset: [0], sizes: [2, 4], strides: [4, 1] : memref<*xi32> to memref<2x4xi32>
    %x = memref.load %r2[%c1, %c2] : memref<2x4xi32>
    %shape = memref.alloca() : memref<2xindex>
    memref.store %c4, %shape[%c0] : memref<2xindex>
    memref.store %c2, %shape[%c1] : memref<2xindex>
    %rs = memref.reshape %buf(%shape) : (memref<8xi32>, memref<2xindex>) -> memref<4x2xi32>
    %y = memref.load %rs[%c2, %c1] : memref<4x2xi32>
    %a = arith.addi %s, %x : i32
    %b = arith.addi %a, %y : i32
    return %b : i32
  }
}
