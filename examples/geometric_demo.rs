use erno::{Cube, Move, ReferenceFrame};

fn main() {
    println!("=== Geometric Move Sequence Demo ===");
    let mut cube = Cube::new(3);

    let moves_str = ["R", "U", "F", "L", "D", "B", "L'", "U2"];
    let mut move_logs = Vec::new();

    for move_string in moves_str {
        let move_instance = match Move::from_notation(move_string, ReferenceFrame::Relative, 3) {
            Ok(mv) => mv,
            Err(e) => {
                println!("Error parsing move {}: {}", move_string, e);
                continue;
            }
        };

        move_logs.push(format!(
            "Move: {:<2} -> Geometric: Axis {:?}, Layer {}, Depth {}, Dir {:?}",
            move_string,
            move_instance.axis,
            move_instance.start_layer,
            move_instance.depth,
            move_instance.direction
        ));

        if let Err(e) = cube.apply_move(move_instance.clone()) {
            println!("Error applying move {}: {}", move_string, e);
        }
    }

    println!("========================================");
    println!("Move Sequence:");
    for log in move_logs {
        println!("{}", log);
    }
    println!("========================================");

    println!("\nFinal State (Physical):");
    println!("{}", cube);

    println!("\nFinal State (Normalized / Solved Perspective):");
    println!("{}", cube.normalized());
}
