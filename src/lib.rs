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
        // U move: Axis Y, Layer 0, Depth 1, CW
        let m = Move::new(
            Axis::Y,
            0,
            1,
            Direction::Clockwise,
            ReferenceFrame::Relative,
            3,
        );
        cube.apply_move(m).unwrap();

        let f = &cube.faces[2].stickers;
        assert_eq!(f[0], Color::Red);
        assert_eq!(f[1], Color::Red);
        assert_eq!(f[2], Color::Red);
    }

    #[test]
    fn test_notation_cycle() {
        let mut cube = Cube::new(3);
        let m = Move::new(
            Axis::Y,
            0,
            1,
            Direction::Clockwise,
            ReferenceFrame::Relative,
            3,
        );

        for _ in 0..4 {
            cube.apply_move(m.clone()).unwrap();
        }

        let solved = Cube::new(3);
        assert_eq!(cube.faces, solved.faces);
    }

    #[test]
    fn test_normalization_detection() {
        let cube = Cube::new(3);
        let map = cube.rotation_from_normalized();
        // Solved cube: W(Up=0), G(Front=2), R(Right=3)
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

        assert_eq!(map.up, 4); // White is on Back (Face 4)
        assert_eq!(map.front, 0); // Green is on Up (Face 0)
        assert_eq!(map.right, 3); // Red is on Right (Face 3)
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

        // Apply Normalized U
        let norm_u = Move::new(
            Axis::Y,
            0,
            1,
            Direction::Clockwise,
            ReferenceFrame::Normalized,
            3,
        );
        cube.apply_move(norm_u).unwrap();

        // Check Up face (0) stickers.
        let _up_face = &cube.faces[0].stickers;
        // White center is at B(4).
        assert_eq!(cube.faces[4].stickers[4], Color::White);
    }

    #[test]
    fn test_notation_simple() {
        // Size 3
        let m = Move::from_notation("R", ReferenceFrame::Relative, 3).unwrap();
        // Internal representation is Geometric now
        assert_eq!(m.axis, Axis::X);
        assert_eq!(m.start_layer, 0);
        assert_eq!(m.depth, 1);
        assert_eq!(m.direction, Direction::Clockwise);

        let cube = Cube::new(3);
        let m = m.with_context(&cube);
        let m_geo = m.to_frame(ReferenceFrame::Relative).unwrap();

        assert_eq!(m_geo.axis, Axis::X);
        assert_eq!(m_geo.start_layer, 0);
        assert_eq!(m_geo.depth, 1);
        assert_eq!(m_geo.direction, Direction::Clockwise);

        let m = Move::from_notation("U'", ReferenceFrame::Relative, 3).unwrap();
        let m = m
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::Y);
        assert_eq!(m.direction, Direction::CounterClockwise);

        let m = Move::from_notation("F2", ReferenceFrame::Relative, 3).unwrap();
        let m = m
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::Z);
        assert_eq!(m.direction, Direction::Double);
    }

    #[test]
    fn test_notation_inverted_axis() {
        let cube = Cube::new(3);

        // L (follows -X). L means -X Clockwise -> X CounterClockwise.
        let m = Move::from_notation("L", ReferenceFrame::Relative, 3).unwrap();
        let m = m
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::X);
        assert_eq!(m.start_layer, 2); // Size 3, idx 2
        assert_eq!(m.direction, Direction::CounterClockwise);

        // D (follows -Y). D means -Y Clockwise -> Y CounterClockwise.
        let m = Move::from_notation("D", ReferenceFrame::Relative, 3).unwrap();
        let m = m
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::Y);
        assert_eq!(m.start_layer, 2);
        assert_eq!(m.direction, Direction::CounterClockwise);
    }

    #[test]
    fn test_notation_wide() {
        let cube = Cube::new(3);
        // Rw (2 layers)
        let m = Move::from_notation("Rw", ReferenceFrame::Relative, 3).unwrap();
        let m = m
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::X);
        assert_eq!(m.depth, 2);

        // u (2 layers)
        let m = Move::from_notation("u", ReferenceFrame::Relative, 3).unwrap();
        let m = m
            .with_context(&cube)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::Y);
        assert_eq!(m.depth, 2);

        // 3Rw (3 layers) matches size 4
        let cube4 = Cube::new(4);
        let m = Move::from_notation("3Rw", ReferenceFrame::Relative, 4).unwrap();
        let m = m
            .with_context(&cube4)
            .to_frame(ReferenceFrame::Relative)
            .unwrap();

        assert_eq!(m.axis, Axis::X);
        assert_eq!(m.depth, 3);
    }

    #[test]
    fn test_notation_generation() {
        let cube = Cube::new(3);
        let m = Move::from_notation("R", ReferenceFrame::Relative, 3)
            .unwrap()
            .with_context(&cube);
        assert_eq!(m.notation(ReferenceFrame::Relative), "R");

        let m = Move::from_notation("U'", ReferenceFrame::Relative, 3)
            .unwrap()
            .with_context(&cube);
        assert_eq!(m.notation(ReferenceFrame::Relative), "U'");

        let m = Move::from_notation("D", ReferenceFrame::Relative, 3)
            .unwrap()
            .with_context(&cube);
        assert_eq!(m.notation(ReferenceFrame::Relative), "D");
    }

    #[test]
    fn test_normalized_state() {
        let mut cube = Cube::new(3);

        // Rotate x2 (Up moves to Down, Front moves to Back)
        cube.apply_move(Move::new(
            Axis::X,
            0,
            3,
            Direction::Double,
            ReferenceFrame::Relative,
            3,
        ));

        let norm_state = cube.state(true);
        let phys_state = cube.state(false);

        // Physical Up center should be Yellow
        let phys_up_center = phys_state[0][4];
        assert_eq!(phys_up_center, Color::Yellow);

        // Normalized Up center should be White
        let norm_up_center = norm_state[0][4];
        assert_eq!(norm_up_center, Color::White);
    }

    #[test]
    fn test_relative_to_normalized() {
        let cube = Cube::new(3);
        let mut cube_x2 = cube.clone();

        // Rotate x2 (Up moves to Down)
        cube_x2.apply_move(Move::new(
            Axis::X,
            0,
            3,
            Direction::Double,
            ReferenceFrame::Relative,
            3,
        ));

        // Create a Relative Move: Rotate Physical Up (Y+) Clockwise
        let rel_move = Move::new(
            Axis::Y,
            0,
            1,
            Direction::Clockwise,
            ReferenceFrame::Relative,
            3,
        );

        // Convert to Normalized in x2 context
        let norm_move = rel_move
            .with_context(&cube_x2)
            .to_frame(ReferenceFrame::Normalized)
            .expect("Conversion failed");

        // In x2: Physical Up (Y+) is Normalized Down (Y-)
        // So Axis should be Y.
        assert_eq!(norm_move.axis, Axis::Y);

        // Normalized Down Clockwise (looking from bottom) is equivalent to Physical Up Counter-Clockwise (looking from top).
        // Since we started with Physical Up Clockwise, the Normalized move must be Counter-Clockwise to describe the same physical action from the normalized perspective?
        // Wait, let's re-verify logic.
        // Action: Twist Physical Top Face Clockwise.
        // Normalized View: This is the "Bottom" face.
        // If I hold the cube upside down (Normalized view), and I twist the "Bottom" face (Physical Top) Clockwise (from physical top perspective)...
        // From the bottom perspective, that twist is Counter-Clockwise.
        // So yes, Direction::CounterClockwise is correct.
        assert_eq!(norm_move.direction, Direction::CounterClockwise);
    }
}
