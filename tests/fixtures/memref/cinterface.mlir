// llvm.emit_c_interface：有秩 memref / 标量实参、memref 结果的 C 包装（_mlir_ciface_*），调用照常走原函数
module attributes {llvm.data_layout = "e-m:e-p:32:32-i64:64-n32-S128"} {
  func.func @dot(%a: memref<4xi32>, %b: memref<?xi32, strided<[?], offset: ?>>, %k: i32) -> i32 attributes {llvm.emit_c_interface} {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %z = arith.constant 0 : i32
    %s = scf.for %i = %c0 to %c4 step %c1 iter_args(%acc = %z) -> (i32) {
      %x = memref.load %a[%i] : memref<4xi32>
      %y = memref.load %b[%i] : memref<?xi32, strided<[?], offset: ?>>
      %p = arith.muli %x, %y : i32
      %q = arith.addi %acc, %p : i32
      scf.yield %q : i32
    }
    %r = arith.addi %s, %k : i32
    return %r : i32
  }

  func.func @pick(%m: memref<2x4xi32>, %i: index) -> memref<4xi32, strided<[1], offset: ?>> attributes {llvm.emit_c_interface} {
    %row = memref.subview %m[%i, 0] [1, 4] [1, 1] : memref<2x4xi32> to memref<4xi32, strided<[1], offset: ?>>
    return %row : memref<4xi32, strided<[1], offset: ?>>
  }

  func.func @twice(%x: i32) -> i32 attributes {llvm.emit_c_interface} {
    %r = arith.addi %x, %x : i32
    return %r : i32
  }

  func.func @entry_cinterface(%k: i32) -> i32 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c8 = arith.constant 8 : index
    %m = memref.alloca() : memref<2x4xi32>
    %flat = memref.reinterpret_cast %m to offset: [0], sizes: [8], strides: [1] : memref<2x4xi32> to memref<8xi32>
    scf.for %i = %c0 to %c8 step %c1 {
      %ii = arith.index_cast %i : index to i32
      %v = arith.muli %ii, %k : i32
      memref.store %v, %flat[%i] : memref<8xi32>
    }
    %r0 = call @pick(%m, %c0) : (memref<2x4xi32>, index) -> memref<4xi32, strided<[1], offset: ?>>
    %r1 = call @pick(%m, %c1) : (memref<2x4xi32>, index) -> memref<4xi32, strided<[1], offset: ?>>
    %a = memref.cast %r0 : memref<4xi32, strided<[1], offset: ?>> to memref<4xi32>
    %b = memref.cast %r1 : memref<4xi32, strided<[1], offset: ?>> to memref<?xi32, strided<[?], offset: ?>>
    %d = call @dot(%a, %b, %k) : (memref<4xi32>, memref<?xi32, strided<[?], offset: ?>>, i32) -> i32
    %t = call @twice(%d) : (i32) -> i32
    return %t : i32
  }
}
