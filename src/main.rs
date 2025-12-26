use std::time::Instant;

const ARRAY_SIZE: usize = 10_000;

// TEST 1: Sum of numbers - Obvious vs Clever

// Obvious: Simple loop to sum numbers
fn sum_obvious(n: u64) -> u64 {
    let mut sum = 0u64;
    for i in 1..=n {
        sum += i;
    }
    sum
}

// Clever: Use the mathematical formula n*(n+1)/2
fn sum_clever(n: u64) -> u64 {
    n * (n + 1) / 2
}

// TEST 2: Array bounds checking - Obvious vs Clever

// Obvious: Access array with bounds checking (default)
fn array_sum_obvious(arr: &[i64]) -> i64 {
    let mut sum = 0i64;
    for i in 0..arr.len() {
        sum += arr[i]; // bounds checked
    }
    sum
}

// Clever: Use iterator to potentially avoid bounds checks
fn array_sum_clever(arr: &[i64]) -> i64 {
    arr.iter().sum()
}

// Even more obvious: Use get() with explicit bounds checking
fn array_sum_extra_safe(arr: &[i64]) -> i64 {
    let mut sum = 0i64;
    for i in 0..arr.len() {
        if let Some(&val) = arr.get(i) {
            sum += val;
        }
    }
    sum
}

// TEST 3: Loop unrolling - Obvious vs Clever

// Obvious: Simple multiplication in a loop
fn multiply_add_obvious(data: &mut [i32], multiplier: i32) {
    for item in data.iter_mut() {
        *item *= multiplier;
    }
}

// Clever: Manual loop unrolling (4x)
fn multiply_add_clever(data: &mut [i32], multiplier: i32) {
    let len = data.len();
    let remainder_start = len - (len % 4);
    
    // Process 4 elements at a time
    for i in (0..remainder_start).step_by(4) {
        data[i] *= multiplier;
        data[i + 1] *= multiplier;
        data[i + 2] *= multiplier;
        data[i + 3] *= multiplier;
    }
    
    // Handle remainder
    for i in remainder_start..len {
        data[i] *= multiplier;
    }
}

// TEST 4: Branch prediction - Obvious vs Clever

// Obvious: Conditional in hot loop
fn count_positive_obvious(data: &[i32]) -> usize {
    let mut count = 0;
    for &val in data {
        if val > 0 {
            count += 1;
        }
    }
    count
}

// Clever: Branchless version using boolean to int conversion
fn count_positive_clever(data: &[i32]) -> usize {
    let mut count = 0;
    for &val in data {
        count += (val > 0) as usize;
    }
    count
}

// TEST 5: Recursion vs Iteration - Fibonacci

// Obvious: Iterative fibonacci
fn fib_iterative(n: u64) -> u64 {
    if n <= 1 {
        return n;
    }
    let mut a = 0u64;
    let mut b = 1u64;
    for _ in 2..=n {
        let temp = a + b;
        a = b;
        b = temp;
    }
    b
}

// Clever: Tail-recursive fibonacci
fn fib_recursive(n: u64) -> u64 {
    fn helper(n: u64, a: u64, b: u64) -> u64 {
        if n == 0 {
            a
        } else {
            helper(n - 1, b, a + b)
        }
    }
    helper(n, 0, 1)
}

// TEST 6: SIMD-friendly code - Dot product

// Obvious: Simple dot product
fn dot_product_obvious(a: &[f64], b: &[f64]) -> f64 {
    let mut sum = 0.0;
    for i in 0..a.len().min(b.len()) {
        sum += a[i] * b[i];
    }
    sum
}

// Clever: Using zip iterator (often auto-vectorized)
fn dot_product_clever(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn benchmark<T, F>(name: &str, iterations: usize, mut f: F) -> (std::time::Duration, T)
where
    F: FnMut() -> T,
{
    for _ in 0..100 {
        std::hint::black_box(f());
    }
    
    let start = Instant::now();
    let mut result = f();
    for _ in 1..iterations {
        result = f();
        std::hint::black_box(&result);
    }
    let duration = start.elapsed();
    
    println!("  {}: {:?} ({} iterations)", name, duration, iterations);
    (duration, result)
}

fn print_comparison(obvious_time: std::time::Duration, clever_time: std::time::Duration) {
    let ratio = obvious_time.as_nanos() as f64 / clever_time.as_nanos() as f64;
    if ratio > 1.1 {
        println!("  → Clever is {:.2}x faster", ratio);
    } else if ratio < 0.9 {
        println!("  → Obvious is {:.2}x faster", 1.0 / ratio);
    } else {
        println!("  → Both are approximately equal (ratio: {:.2})", ratio);
    }
    println!();
}

fn main() {
    println!("TEST 1: Sum of numbers (1 to 1,000,000)");
    let n = 1_000_000u64;
    let (t1, r1) = benchmark("Obvious (loop)", 1000, || sum_obvious(n));
    let (t2, r2) = benchmark("Clever (formula)", 1000, || sum_clever(n));
    assert_eq!(r1, r2, "Results should match!");
    print_comparison(t1, t2);
    
    // Test 2: Array sum with bounds checking
    println!("TEST 2: Array sum ({} elements)", ARRAY_SIZE);
    let arr: Vec<i64> = (0..ARRAY_SIZE as i64).collect();
    let (t1, r1) = benchmark("Obvious (index)", 10000, || array_sum_obvious(&arr));
    let (t2, r2) = benchmark("Clever (iter)", 10000, || array_sum_clever(&arr));
    let (t3, r3) = benchmark("Extra safe (get)", 10000, || array_sum_extra_safe(&arr));
    assert_eq!(r1, r2);
    assert_eq!(r2, r3);
    println!("  Comparison (obvious vs clever):");
    print_comparison(t1, t2);
    println!("  Comparison (obvious vs extra safe):");
    print_comparison(t1, t3);
    
    // Test 3: Loop unrolling
    println!("TEST 3: Multiply array elements ({} elements)", ARRAY_SIZE);
    let (t1, _) = benchmark("Obvious", 10000, || {
        let mut data: Vec<i32> = (0..ARRAY_SIZE as i32).collect();
        multiply_add_obvious(&mut data, 3);
        data
    });
    let (t2, _) = benchmark("Clever (unrolled)", 10000, || {
        let mut data: Vec<i32> = (0..ARRAY_SIZE as i32).collect();
        multiply_add_clever(&mut data, 3);
        data
    });
    print_comparison(t1, t2);
    
    // Test 4: Branch prediction
    println!("TEST 4: Count positive numbers ({} elements, random data)", ARRAY_SIZE);
    let random_data: Vec<i32> = (0..ARRAY_SIZE)
        .map(|i| ((i * 1103515245 + 12345) % 1000) as i32 - 500)
        .collect();
    let (t1, r1) = benchmark("Obvious (branch)", 10000, || count_positive_obvious(&random_data));
    let (t2, r2) = benchmark("Clever (branchless)", 10000, || count_positive_clever(&random_data));
    assert_eq!(r1, r2);
    print_comparison(t1, t2);
    
    // Test 5: Fibonacci
    println!("TEST 5: Fibonacci(50)");
    let (t1, r1) = benchmark("Iterative", 1_000_000, || fib_iterative(50));
    let (t2, r2) = benchmark("Tail-recursive", 1_000_000, || fib_recursive(50));
    assert_eq!(r1, r2);
    print_comparison(t1, t2);
    
    // Test 6: Dot product
    println!("TEST 6: Dot product ({} elements)", ARRAY_SIZE);
    let vec_a: Vec<f64> = (0..ARRAY_SIZE).map(|i| i as f64 * 0.1).collect();
    let vec_b: Vec<f64> = (0..ARRAY_SIZE).map(|i| i as f64 * 0.2).collect();
    let (t1, r1) = benchmark("Obvious (index)", 10000, || dot_product_obvious(&vec_a, &vec_b));
    let (t2, r2) = benchmark("Clever (zip)", 10000, || dot_product_clever(&vec_a, &vec_b));
    assert!((r1 - r2).abs() < 0.001, "Results should match!");
    print_comparison(t1, t2);
}
