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
            let param = args[1].parse::<u32>().unwrap_or(1001);
            let result = problem(Some(param));
            println!("Result: {}", result)
        }
    } else {
        let result = problem(None);
        println!("Result: {}", result);
    }
}

fn problem(param: Option<u32>) -> u32 {
    let max_grid_size = param.unwrap_or(1001);
    // Implementation for solving the problem goes here
    let mut sum = 1; // Starting with the center value
    let mut n = 1;
    for layer in 1..=(max_grid_size - 1) / 2 {
        let step_size = layer * 2;
        for _ in 1..=4 {
            n += step_size;
            sum += n;
        }
    }
    sum
}
