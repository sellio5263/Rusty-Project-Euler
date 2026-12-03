use rusty_project_euler::helper::factors::get_divisors;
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
            let _param = args[1].parse::<u32>().unwrap_or(0);
            let result = problem(Some(_param));
            println!("Result: {}", result)
        }
    } else {
        let result = problem(None);
        println!("Result: {}", result);
    }
}

fn problem(_param: Option<u32>) -> u32 {
    let mut sum = 0;
    for prod in 1..=9876 {
        let divisors = get_divisors(prod);
        for d in divisors {
            let complement = prod / d;
            let mut digits = format!("{}{}{}", d, complement, prod)
                .chars()
                .collect::<Vec<char>>();
            digits.sort_unstable();
            if digits == ['1', '2', '3', '4', '5', '6', '7', '8', '9'] {
                sum += prod;
                break;
            }
        }
    }
    sum
}
