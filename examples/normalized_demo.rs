use erno::{Axis, Cube, Direction, Move, ReferenceFrame};

fn main() {
    println!("=== Normalized Move Demo ===");
    println!("Resetting Cube...");
    let mut cube = Cube::new(3);

    println!("Applying x2 Rotation (Physical)...");
    let move_x2 = Move::new(
        Axis::X,
        0,
        3,
        Direction::Double,
        ReferenceFrame::Relative,
        3,
    );
    cube.apply_move(move_x2).unwrap();

    println!("Physical State after x2:");
    println!("{}", cube);

    println!("Applying Normalized 'U' Move...");
    let normalized_move_u = Move::from_notation("U", ReferenceFrame::Normalized, 3).unwrap();
    cube.apply_move(normalized_move_u).unwrap();

    println!("Physical State after Normalized U:");
    println!("{}", cube);
}
