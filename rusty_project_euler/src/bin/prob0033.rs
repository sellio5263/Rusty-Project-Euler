use rusty_project_euler::helper::digits::{get_shared_digits, remove_digits_in_place};
use rusty_project_euler::helper::factors::gcd;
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
    let mut prod_num = 1;
    let mut prod_den = 1;
    for den in 10..=99 {
        for num in 10..den {
            let shared_digits = get_shared_digits(num, den);
            if !shared_digits.is_empty() && !shared_digits.contains(&0) {
                let new_num = remove_digits_in_place(num, shared_digits.clone());
                let new_den = remove_digits_in_place(den, shared_digits);
                if new_den != 0 && num * new_den == new_num * den {
                    // a/b = c/d => a*d = b*c
                    prod_num *= new_num;
                    prod_den *= new_den;
                }
            }
        }
    }

    prod_den / gcd(prod_num, prod_den)
}
