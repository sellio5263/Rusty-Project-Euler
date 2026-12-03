const COINS: [u32; 8] = [1, 2, 5, 10, 20, 50, 100, 200];

pub fn count_ways_to_make_change(amount: u32) -> u64 {
    let mut ways = vec![0; (amount + 1) as usize];
    ways[0] = 1;

    for &coin in COINS.iter() {
        for j in coin..=amount {
            ways[j as usize] += ways[(j - coin) as usize];
        }
    }

    ways[amount as usize]
}
