// 地址空间：memref<…, 1> 的实参 / 结果（ptr<1>）、memory_space_cast（addrspacecast）、无秩的地址空间转换
module attributes {llvm.data_layout = "e-m:e-p:32:32-i64:64-n32-S128"} {
  func.func @scale1(%m: memref<?xi32, 1>, %k: i32) -> memref<?xi32, 1> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %n = memref.dim %m, %c0 : memref<?xi32, 1>
    scf.for %i = %c0 to %n step %c1 {
      %x = memref.load %m[%i] : memref<?xi32, 1>
      %y = arith.muli %x, %k : i32
      memref.store %y, %m[%i] : memref<?xi32, 1>
    }
    return %m : memref<?xi32, 1>
  }

  func.func @rank_of(%u: memref<*xi32, 1>) -> index {
    %r = memref.rank %u : memref<*xi32, 1>
    return %r : index
  }

  func.func @entry_addrspace(%k: i32, %j: i32) -> i32 {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c3 = arith.constant 3 : index
    %c6 = arith.constant 6 : index
    %buf = memref.alloca() : memref<6xi32>
    scf.for %i = %c0 to %c6 step %c1 {
      %ii = arith.index_cast %i : index to i32
      %v = arith.addi %ii, %j : i32
      memref.store %v, %buf[%i] : memref<6xi32>
    }
    %d = memref.cast %buf : memref<6xi32> to memref<?xi32>
    %g = memref.memory_space_cast %d : memref<?xi32> to memref<?xi32, 1>
    %s = call @scale1(%g, %k) : (memref<?xi32, 1>, i32) -> memref<?xi32, 1>
    %back = memref.memory_space_cast %s : memref<?xi32, 1> to memref<?xi32>
    %x = memref.load %back[%c3] : memref<?xi32>
    %u = memref.cast %s : memref<?xi32, 1> to memref<*xi32, 1>
    %u0 = memref.memory_space_cast %u : memref<*xi32, 1> to memref<*xi32>
    %u1 = memref.memory_space_cast %u0 : memref<*xi32> to memref<*xi32, 1>
    %r = call @rank_of(%u1) : (memref<*xi32, 1>) -> index
    %ri = arith.index_cast %r : index to i32
    %y = memref.load %buf[%c1] : memref<6xi32>
    %a = arith.addi %x, %y : i32
    %b = arith.addi %a, %ri : i32
    return %b : i32
  }
}
