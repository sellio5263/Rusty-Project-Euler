use factorial::Factorial;

pub fn get_shared_digits(a: u32, b: u32) -> Vec<u32> {
    let mut shared_digits = Vec::new();
    let a_digits = get_digits(a);
    let b_digits = get_digits(b);

    for digit in a_digits.iter() {
        if b_digits.contains(digit) && !shared_digits.contains(digit) {
            shared_digits.push(*digit);
        }
    }

    shared_digits
}

pub fn get_digits(mut n: u32) -> Vec<u32> {
    let mut digits = Vec::new();

    while n > 0 {
        digits.push(n % 10);
        n /= 10;
    }

    digits
}

pub fn remove_digits_in_place(mut n: u32, digits_to_remove: Vec<u32>) -> u32 {
    let mut result = 0;
    let mut multiplier = 1;

    while n > 0 {
        let digit = n % 10;
        if !digits_to_remove.contains(&digit) {
            result += digit * multiplier;
            multiplier *= 10;
        }
        n /= 10;
    }

    result
}

pub fn sum_digit_factorials(n: u32) -> u32 {
    let mut sum = 0;
    let mut num = n;

    while num > 0 {
        let digit = num % 10;
        sum += digit.factorial();
        num /= 10;
    }

    sum
}

pub fn all_digit_rotations(n: u32) -> Vec<u32> {
    let mut rotations = Vec::new();
    let digits = get_digits(n);
    let num_digits = digits.len();

    for i in 0..num_digits {
        let mut rotation = 0;
        for j in 0..num_digits {
            rotation *= 10;
            rotation += digits[(i + j) % num_digits];
        }
        rotations.push(rotation);
    }

    rotations
}
