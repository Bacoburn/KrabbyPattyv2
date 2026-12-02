use std::env;
use std::process;

pub fn oob_grid_cell(value: i32, mode: u8) -> Option<i32> {
    // Validate value range
    if value < -99 || value > 99 {
        return None;
    }
    
    // Validate mode
    if mode != 0 && mode != 1 {
        return None;
    }
    
    // Compute row and column
    let abs_value = value.abs();
    let row = abs_value % 2;
    let column = if mode == 0 { abs_value % 3 } else { 3 };
    
    // Define the grid
    let grid = [[10, 11, 12], [13, 14, 15]];
    
    // Safe indexing
    let row_slice = grid.get(row as usize)?;
    let val = row_slice.get(column as usize)?;
    
    Some(*val)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Check argument count
    if args.len() != 3 {
        println!("invalid");
        return;
    }
    
    // Parse value
    let value_str = &args[1];
    let value: i32 = match value_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate value range
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    
    // Parse mode
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };
    
    // Validate mode range
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    
    // Compute result
    match oob_grid_cell(value, mode) {
        Some(result) => println!("{}", result),
        None => println!("invalid"),
    }
}
