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

/*
    The highest number that could be written as the sum of its digits raised to the fifth power is 6 * 9^5 = 354294,
    since 7 * 9^5 = 413343 is still a six digit number and the sums won't catch up after that.
*/
fn problem(_param: Option<u32>) -> u32 {
    let upper_limit = 6 * 9_u32.pow(5);
    let mut sum = 0;

    for i in 2..upper_limit {
        let fifth_power_sum = i
            .to_string()
            .chars()
            .map(|c| c.to_digit(10).unwrap().pow(5))
            .sum::<u32>();
        if fifth_power_sum == i {
            sum += i;
        }
    }

    sum
}
