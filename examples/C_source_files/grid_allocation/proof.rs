#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let rows: i64 = kani::any();
    let cols: i64 = kani::any();
    let row: i64 = kani::any();
    let col: i64 = kani::any();
    let expected = if (1..=64).contains(&rows)
        && (1..=64).contains(&cols)
        && rows * cols <= 64
        && (0..rows).contains(&row)
        && (0..cols).contains(&col)
    {
        Some(((rows * cols) as usize, (row * cols + col + 1) as usize))
    } else {
        None
    };
    assert_eq!(candidate::grid_cell(rows, cols, row, col), expected);
}
