pub fn valid_sample(value: f64) -> bool {
    value.is_finite() && value.abs() <= 1e100
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        println!("invalid");
        std::process::exit(0);
    }

    let mut mean: f64 = 0.0;
    for (i, arg) in args[1..].iter().enumerate() {
        let index = (i + 1) as f64;
        let value: f64 = match arg.parse::<f64>() {
            Ok(v) => v,
            Err(_) => {
                println!("invalid");
                std::process::exit(0);
            }
        };
        if !valid_sample(value) {
            println!("invalid");
            std::process::exit(0);
        }
        mean += (value - mean) / index;
    }
    println!("{:.3}", mean);
    std::process::exit(0);
}
