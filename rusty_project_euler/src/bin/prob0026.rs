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

fn problem(param: Option<u32>) -> u32 {
    let upper_limit = param.unwrap_or(1000);

    let mut max_length = 0;
    let mut max_d = -1;

    for d in 2..upper_limit {
        let mut n = 1;
        let mut n_vals = vec![10];

        while !n_vals.contains(&0) && n_vals.iter().filter(|&&x| x == n).count() != 2 {
            while d > n {
                n *= 10;
            }
            n %= d;
            n *= 10;
            // println!("n: {}", n);
            n_vals.push(n);
        }

        if !n_vals.contains(&0) {
            let length = n_vals.len() - 1 - n_vals.iter().position(|v| *v == n).unwrap_or(0);
            if length > max_length {
                max_length = length;
                max_d = d as i32;
            }
        }
    }
    max_d as u32
}
