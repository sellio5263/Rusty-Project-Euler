use rusty_project_euler::helper::mega_int::mega_int_from_string;
use std::collections::HashSet;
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
            let param = args[1].parse::<u32>().unwrap_or(100);
            let result = problem(Some(param));
            println!("Result: {}", result)
        }
    } else {
        let result = problem(None);
        println!("Result: {}", result);
    }
}

fn problem(param: Option<u32>) -> u32 {
    let upper_limit = param.unwrap_or(100);
    let mut distinct_powers = HashSet::with_capacity(upper_limit as usize * upper_limit as usize);
    for a in 2..=upper_limit {
        let base = mega_int_from_string(&a.to_string());
        let mut current = base.clone();
        for _ in 2..=upper_limit {
            current = current.multiply(&base);
            let result = current.clone();
            distinct_powers.insert(result);
        }
    }
    distinct_powers.len() as u32
}

// fn _problem_old(param: Option<u32>) -> u32 {
//     let upper_limit = param.unwrap_or(100);
//     let mut distinct_powers = HashSet::with_capacity(upper_limit as usize * upper_limit as usize);
//     for a in 2..=upper_limit {
//         let base = mega_int_from_string(&a.to_string());
//         for b in 2..=upper_limit {
//             let result = base.power(b);
//             distinct_powers.insert(result);
//         }
//     }
//     distinct_powers.len() as u32
// }
