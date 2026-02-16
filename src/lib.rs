pub mod cube;
pub mod face;
pub mod moves;

pub use cube::Cube;
pub use face::{Color, Face};
pub use moves::{Axis, Direction, Move, ReferenceFrame, RotationMap};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_cube() {
        let cube = Cube::new(3);
        assert_eq!(cube.size, 3);
        assert_eq!(cube.faces.len(), 6);
    }

    #[test]
    fn test_u_move() {
        let mut cube = Cube::new(3);
        let move_instance = Move::new(
            Axis::Y,
            2,
            1,
            Direction::CounterClockwise,
            ReferenceFrame::Relative,
            3,
        );
        cube.apply_move(move_instance).unwrap();

        let face_stickers = &cube.faces[2].stickers;
        assert_eq!(face_stickers[0], Color::Red);
        assert_eq!(face_stickers[1], Color::Red);
        assert_eq!(face_stickers[2], Color::Red);
    }

    #[test]
    fn test_notation_cycle() {
        let mut cube = Cube::new(3);
        let move_instance = Move::new(
            Axis::Y,
            0,
            1,
            Direction::Clockwise,
            ReferenceFrame::Relative,
            3,
        );

        for _ in 0..4 {
            cube.apply_move(move_instance.clone()).unwrap();
        }

        let solved = Cube::new(3);
        assert_eq!(cube.faces, solved.faces);
    }

    #[test]
    fn test_normalization_detection() {
        let cube = Cube::new(3);
        let map = cube.rotation_from_normalized();
        assert_eq!(map.up, 0);
        assert_eq!(map.front, 2);
        assert_eq!(map.right, 3);
    }

    #[test]
    fn test_normalization_rotated() {
        let mut cube = Cube::new(3);
        let x_rot = Move::new(
            Axis::X,
            0,
            3,
            Direction::Clockwise,
            ReferenceFrame::Relative,
            3,
        );
        cube.apply_move(x_rot).unwrap();

        let map = cube.rotation_from_normalized();

        assert_eq!(map.up, 2);
        assert_eq!(map.front, 5);
        assert_eq!(map.right, 3);
    }

    #[test]
    fn test_normalized_move() {
        let mut cube = Cube::new(3);
        let x_rot = Move::new(
            Axis::X,
            0,
            3,
            Direction::Clockwise,
            ReferenceFrame::Relative,
            3,
        );
        cube.apply_move(x_rot).unwrap();

        let normalized_move_u = Move::new(
            Axis::Y,
            0,
            1,
            Direction::Clockwise,
            ReferenceFrame::Normalized,
            3,
        );
        cube.apply_move(normalized_move_u).unwrap();

        assert_eq!(cube.faces[2].stickers[4], Color::White);
    }

    #[test]
    fn test_notation_simple() {
        let move_instance = Move::from_notation("R", ReferenceFrame::Relative, 3).unwrap();
        assert_eq!(move_instance.axis, Axis::X);
        assert_eq!(move_instance.start_layer, 2);
        assert_eq!(move_instance.depth, 1);
        assert_eq!(move_instance.direction, Direction::CounterClockwise);

        let cube = Cube::new(3);
        let move_instance = move_instance.with_context(&cube);
        let move_geo = move_instance.to_frame(ReferenceFrame::Relative).unwrap();

        assert_eq!(move_geo.axis, Axis::X);
        assert_eq!(move_geo.start_layer, 2);
        assert_eq!(move_geo.depth, 1);
        assert_eq!(move_geo.direction, Direction::CounterClockwise);

        let move_instance = Move::from_notation("U'", ReferenceFrame::Relative, 3).unwrap();
        let move_instance = move_instance
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(move_instance.axis, Axis::Y);
        assert_eq!(move_instance.direction, Direction::Clockwise);

        let move_instance = Move::from_notation("F2", ReferenceFrame::Relative, 3).unwrap();
        let move_instance = move_instance
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(move_instance.axis, Axis::Z);
        assert_eq!(move_instance.direction, Direction::Double);
    }

    #[test]
    fn test_notation_inverted_axis() {
        let cube = Cube::new(3);

        let move_instance = Move::from_notation("L", ReferenceFrame::Relative, 3).unwrap();
        let move_instance = move_instance
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(move_instance.axis, Axis::X);
        assert_eq!(move_instance.start_layer, 0);
        assert_eq!(move_instance.direction, Direction::Clockwise);

        let move_instance = Move::from_notation("D", ReferenceFrame::Relative, 3).unwrap();
        let move_instance = move_instance
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(move_instance.axis, Axis::Y);
        assert_eq!(move_instance.start_layer, 0);
        assert_eq!(move_instance.direction, Direction::Clockwise);
    }

    #[test]
    fn test_notation_wide() {
        let cube = Cube::new(3);
        let move_instance = Move::from_notation("Rw", ReferenceFrame::Relative, 3).unwrap();
        let move_instance = move_instance
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(move_instance.axis, Axis::X);
        assert_eq!(move_instance.depth, 2);

        let move_instance = Move::from_notation("u", ReferenceFrame::Relative, 3).unwrap();
        assert_eq!(move_instance.axis, Axis::Y);
        assert_eq!(move_instance.depth, 2);

        let cube4 = Cube::new(4);
        let move_instance = Move::from_notation("3Rw", ReferenceFrame::Relative, 4).unwrap();
        let move_instance = move_instance
            .with_context(&cube4)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(move_instance.axis, Axis::X);
        assert_eq!(move_instance.depth, 3);
    }

    #[test]
    fn test_notation_generation() {
        let cube = Cube::new(3);
        let move_instance = Move::from_notation("R", ReferenceFrame::Relative, 3)
            .unwrap()
            .with_context(&cube);
        assert_eq!(move_instance.notation(ReferenceFrame::Relative), "R");

        let move_instance = Move::from_notation("U'", ReferenceFrame::Relative, 3)
            .unwrap()
            .with_context(&cube);
        assert_eq!(move_instance.notation(ReferenceFrame::Relative), "U'");

        let move_instance = Move::from_notation("D", ReferenceFrame::Relative, 3)
            .unwrap()
            .with_context(&cube);
        assert_eq!(move_instance.notation(ReferenceFrame::Relative), "D");
    }

    #[test]
    fn test_normalized_state() {
        let mut cube = Cube::new(3);

        cube.apply_move(Move::new(
            Axis::X,
            0,
            3,
            Direction::Double,
            ReferenceFrame::Relative,
            3,
        ))
        .unwrap();

        let norm_state = cube.normalized().state();
        let phys_state = cube.state();

        let phys_up_center = phys_state[0][4];
        assert_eq!(phys_up_center, Color::Yellow);

        let norm_up_center = norm_state[0][4];
        assert_eq!(norm_up_center, Color::White);
    }

    #[test]
    fn test_relative_to_normalized() {
        let cube = Cube::new(3);
        let mut cube_x2 = cube.clone();

        cube_x2
            .apply_move(Move::new(
                Axis::X,
                0,
                3,
                Direction::Double,
                ReferenceFrame::Relative,
                3,
            ))
            .unwrap();

        let rel_move = Move::new(
            Axis::Y,
            0,
            1,
            Direction::CounterClockwise,
            ReferenceFrame::Relative,
            3,
        );

        let norm_move = rel_move
            .with_context(&cube_x2)
            .to_frame(ReferenceFrame::Normalized)
            .expect("Conversion failed");

        assert_eq!(norm_move.axis, Axis::Y);

        assert_eq!(norm_move.direction, Direction::Clockwise);
    }

    #[test]
    fn test_geometric_demo_sequence() {
        let mut cube = Cube::new(3);

        let moves_str = ["R", "U", "F", "L", "D", "B", "L'", "U2"];

        for move_string in moves_str {
            let move_instance =
                Move::from_notation(move_string, ReferenceFrame::Relative, 3).unwrap();
            cube.apply_move(move_instance).unwrap();
        }

        let state = cube.state();
        let norm_state = cube.normalized().state();

        println!("Test Cube State (Physical):\n{}", cube);

        println!("Test Cube State (Physical):\n{}", cube);

        println!("Norm State Raw:");
        for face_idx in 0..6 {
            println!("Face {}: {:?}", face_idx, norm_state[face_idx]);
        }

        let expected_physical = vec![
            vec![
                Color::Yellow,
                Color::Orange,
                Color::Blue,
                Color::White,
                Color::White,
                Color::White,
                Color::Red,
                Color::Red,
                Color::White,
            ], // Up (Face 0)
            vec![
                Color::Green,
                Color::Blue,
                Color::White,
                Color::Orange,
                Color::Orange,
                Color::Blue,
                Color::White,
                Color::White,
                Color::Blue,
            ], // Left (Face 1)
            vec![
                Color::Green,
                Color::White,
                Color::Orange,
                Color::Yellow,
                Color::Green,
                Color::Red,
                Color::Orange,
                Color::Yellow,
                Color::Yellow,
            ], // Front (Face 2)
            vec![
                Color::Green,
                Color::Green,
                Color::Red,
                Color::Green,
                Color::Red,
                Color::Blue,
                Color::Orange,
                Color::Yellow,
                Color::Blue,
            ], // Right (Face 3)
            vec![
                Color::Yellow,
                Color::Green,
                Color::Red,
                Color::Red,
                Color::Blue,
                Color::Blue,
                Color::Red,
                Color::Yellow,
                Color::Blue,
            ], // Back (Face 4)
            vec![
                Color::Yellow,
                Color::Green,
                Color::Green,
                Color::Orange,
                Color::Yellow,
                Color::Red,
                Color::Orange,
                Color::Orange,
                Color::White,
            ], // Down (Face 5)
        ];

        assert_eq!(state, expected_physical, "Physical state mismatch");

        // Expected Normalized State
        let expected_normalized = vec![
            vec![
                Color::White,
                Color::Orange,
                Color::Green,
                Color::White,
                Color::Orange,
                Color::Blue,
                Color::Blue,
                Color::Blue,
                Color::White,
            ], // Up (Face 0)
            vec![
                Color::Orange,
                Color::Orange,
                Color::Yellow,
                Color::Orange,
                Color::Yellow,
                Color::Green,
                Color::White,
                Color::Red,
                Color::Green,
            ], // Left (Face 1)
            vec![
                Color::Orange,
                Color::Yellow,
                Color::Green,
                Color::Yellow,
                Color::Green,
                Color::White,
                Color::Yellow,
                Color::Red,
                Color::Orange,
            ], // Front (Face 2)
            vec![
                Color::Red,
                Color::White,
                Color::Yellow,
                Color::Red,
                Color::White,
                Color::Orange,
                Color::White,
                Color::White,
                Color::Blue,
            ], // Right (Face 3)
            vec![
                Color::Red,
                Color::Blue,
                Color::Blue,
                Color::Green,
                Color::Blue,
                Color::Yellow,
                Color::Yellow,
                Color::Red,
                Color::Red,
            ], // Back (Face 4)
            vec![
                Color::Orange,
                Color::Green,
                Color::Green,
                Color::Yellow,
                Color::Red,
                Color::Green,
                Color::Blue,
                Color::Blue,
                Color::Red,
            ], // Down (Face 5)
        ];

        assert_eq!(norm_state, expected_normalized, "Normalized state mismatch");
    }
}
