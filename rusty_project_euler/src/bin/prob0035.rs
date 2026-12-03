use rusty_project_euler::helper::digits::{all_digit_rotations, get_digits};
use rusty_project_euler::helper::primes::list_primes_up_to;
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
            let param = args[1].parse::<u32>().unwrap_or(1000000);
            let result = problem(Some(param));
            println!("Result: {}", result)
        }
    } else {
        let result = problem(None);
        println!("Result: {}", result);
    }
}

fn problem(param: Option<u32>) -> u32 {
    let upper_limit = param.unwrap_or(1000000);
    let mut count = 0;
    let mut primes = list_primes_up_to(upper_limit);
    primes.sort_unstable(); // Ensure the primes are sorted for binary search

    for i in 1..upper_limit {
        let digits = get_digits(i);
        if digits.contains(&0)
            || digits.contains(&2)
            || digits.contains(&4)
            || digits.contains(&5)
            || digits.contains(&6)
            || digits.contains(&8)
        {
            continue; // Skip numbers containing the digits 0, 2, 4, 5, 6, or 8
        }

        let rotations = all_digit_rotations(i);
        let mut all_prime = true;
        for &rotation in &rotations {
            if primes.binary_search(&rotation).is_err() {
                all_prime = false;
                break;
            }
        }
        if all_prime {
            count += 1;
        }
    }

    count
}
