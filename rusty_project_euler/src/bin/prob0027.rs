use rusty_project_euler::helper::primes::{is_prime, list_primes_up_to};
use std::env;
use std::time::Instant;

fn main() {
    // Flag Possible: --time|-t: Measure execution time
    let args = env::args().collect::<Vec<String>>();
    // dbg!(&args);
    if args.len() > 1 {
        if args.contains(&"--time".into()) || args.contains(&"-t".into()) {
            let start = Instant::now();
            let result = problem(None);
            let duration = start.elapsed();
            println!("Result: {}", result);
            println!("Time elapsed: {:?}", duration);
        } else {
            let param = args[1].parse::<u32>().unwrap_or(1000);
            let result = problem(Some(param));
            println!("Result: {}", result)
        }
    } else {
        let result = problem(None);
        println!("Result: {}", result);
    }
}

fn problem(param: Option<u32>) -> i32 {
    let bound = param.unwrap_or(1000) as i32;

    let mut max_num_primes = 0;
    let mut max_a = 0;
    let mut max_b = 0;
    let prime_list = list_primes_up_to(bound as u32);

    for a in -bound..bound {
        for b_ptr in &prime_list {
            let b = *b_ptr;
            let f_of_1 = a + b as i32 + 1;
            if f_of_1 < 0 || !is_prime(f_of_1 as u32) {
                continue;
            }

            let mut n = 0;
            let mut value = equation(n, a, b as i32);

            while value >= 2 && is_prime(value as u32) {
                n += 1;
                value = equation(n, a, b as i32);
            }

            if n > max_num_primes {
                max_num_primes = n;
                max_a = a;
                max_b = b as i32;
            }
        }
    }
    // Implementation for the problem goes here
    max_a * max_b
}

fn equation(n: i32, a: i32, b: i32) -> i32 {
    n.pow(2) + (a * n) + b
}
