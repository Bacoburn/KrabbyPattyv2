pub fn invoice_total(quantity: u64, unit_cents: u64) -> Option<u64> {
    quantity.checked_mul(unit_cents)
}

fn parse_amount(text: &str) -> Option<u64> {
    text.parse::<u64>().ok()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 3 {
        println!("invalid");
        std::process::exit(0);
    }

    let quantity = match parse_amount(&args[1]) {
        Some(v) => v,
        None => {
            println!("invalid");
            std::process::exit(0);
        }
    };

    let unit_cents = match parse_amount(&args[2]) {
        Some(v) => v,
        None => {
            println!("invalid");
            std::process::exit(0);
        }
    };

    match invoice_total(quantity, unit_cents) {
        Some(cents) => {
            let dollars = cents / 100;
            let remainder = cents % 100;
            println!("{}.{}", dollars, format!("{:02}", remainder));
            std::process::exit(0);
        }
        None => {
            println!("overflow");
            std::process::exit(0);
        }
    }
}
