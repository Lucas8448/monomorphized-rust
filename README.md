# Rust Compiler Optimization Benchmark

This project demonstrates how Rust's LLVM-based compiler optimizes code by comparing "obvious" implementations against "clever" versions.

## Running the Benchmark

```bash
cargo run --release
```

Always use `--release` mode. Debug builds disable optimizations, making comparisons meaningless.

## Benchmark Results

### Test 1: Sum of Numbers (1 to 1,000,000)

| Implementation       | Time   | Description                           |
| -------------------- | ------ | ------------------------------------- |
| **Obvious** (loop)   | ~496ms | Simple `for` loop summing each number |
| **Clever** (formula) | ~375ns | Mathematical formula `n*(n+1)/2`      |

**Result: Clever is ~1,300,000× faster**

---

### Test 2: Array Sum (10,000 elements)

| Implementation        | Time   | Description                         |
| --------------------- | ------ | ----------------------------------- |
| **Obvious** (index)   | ~6.1ms | `for i in 0..len { sum += arr[i] }` |
| **Clever** (iterator) | ~6.3ms | `arr.iter().sum()`                  |
| **Extra safe** (get)  | ~6.5ms | Using `arr.get(i)` with `Option`    |

**Result: All approximately equal**

---

### Test 3: Loop Unrolling - Multiply Array Elements (10,000 elements)

| Implementation        | Time    | Description                              |
| --------------------- | ------- | ---------------------------------------- |
| **Obvious**           | ~13ms   | Simple `for item in data { *item *= n }` |
| **Clever** (unrolled) | ~12.7ms | Manual 4× loop unrolling                 |

**Result: Approximately equal**

---

### Test 4: Branch Prediction - Count Positive Numbers (10,000 elements)

| Implementation          | Time    | Description                   |
| ----------------------- | ------- | ----------------------------- |
| **Obvious** (branch)    | ~11.8ms | `if val > 0 { count += 1 }`   |
| **Clever** (branchless) | ~11.6ms | `count += (val > 0) as usize` |

**Result: Approximately equal**

---

### Test 5: Fibonacci(50)

| Implementation     | Time   | Description                          |
| ------------------ | ------ | ------------------------------------ |
| **Iterative**      | ~22ms  | Traditional loop with temp variables |
| **Tail-recursive** | ~272µs | Tail-recursive helper function       |

**Result: Tail-recursive is ~80× faster**

---

### Test 6: Dot Product (10,000 elements)

| Implementation      | Time  | Description                                |
| ------------------- | ----- | ------------------------------------------ |
| **Obvious** (index) | ~69ms | `for i in 0..len { sum += a[i] * b[i] }`   |
| **Clever** (zip)    | ~69ms | `a.iter().zip(b).map(\|(x,y)\| x*y).sum()` |

**Result: Approximately equal**
