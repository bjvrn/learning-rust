fn main() {
    // Enter the nth Fibonacci number position
    let position = 23;

    let num = get_fibonacci_number(position);
    println!("The {position}th Fibonacci number is: {num}");
}

fn get_fibonacci_number(position: u32) -> u32 {
    if position == 0 {
        return 0;
    } else {
        return compute_fibonacci_number(position);
    }
}

fn compute_fibonacci_number(position: u32) -> u32 {
    let mut f: [u32; 2] = [0, 1];

    for _n in 1..position {
        let f_n_min_2 = f[0];
        let f_n_min_1 = f[1];

        let f_n = f_n_min_1 + f_n_min_2;

        f[0] = f_n_min_1;
        f[1] = f_n;
    }

    return f[1];
}

