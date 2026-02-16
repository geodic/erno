use crate::face::{Color, Face};
use crate::moves::{Axis, Direction, Move, ReferenceFrame, RotationMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cube {
    pub size: usize,
    pub faces: Vec<Face>,
    pub history: Vec<Move>,
}

impl Cube {
    pub fn new(size: usize) -> Self {
        let faces = vec![
            Face::new(Color::White, size),
            Face::new(Color::Orange, size),
            Face::new(Color::Green, size),
            Face::new(Color::Red, size),
            Face::new(Color::Blue, size),
            Face::new(Color::Yellow, size),
        ];
        Self {
            size,
            faces,
            history: Vec::new(),
        }
    }

    pub fn state(&self, normalized: bool) -> Vec<Vec<Color>> {
        if !normalized {
            return self.faces.iter().map(|f| f.stickers.clone()).collect();
        }

        let map = self.rotation_from_normalized();
        let mut temp_cube = self.clone();

        // 1. Fix Up face
        match map.up {
            0 => {}
            5 => {
                temp_cube.perform_rotation(Axis::X, 0, self.size, Direction::Double);
            }
            2 => {
                temp_cube.perform_rotation(Axis::X, 0, self.size, Direction::CounterClockwise);
            }
            4 => {
                temp_cube.perform_rotation(Axis::X, 0, self.size, Direction::Clockwise);
            }
            3 => {
                temp_cube.perform_rotation(Axis::Z, 0, self.size, Direction::CounterClockwise);
            }
            1 => {
                temp_cube.perform_rotation(Axis::Z, 0, self.size, Direction::Clockwise);
            }
            _ => {}
        }

        // 2. Fix Front face
        // After fixing Up, Front can only be at 2, 3, 4, 1 (F, R, B, L)
        let map = temp_cube.rotation_from_normalized();
        match map.front {
            2 => {}
            3 => {
                temp_cube.perform_rotation(Axis::Y, 0, self.size, Direction::Clockwise);
            }
            4 => {
                temp_cube.perform_rotation(Axis::Y, 0, self.size, Direction::Double);
            }
            1 => {
                temp_cube.perform_rotation(Axis::Y, 0, self.size, Direction::CounterClockwise);
            }
            _ => {}
        }

        temp_cube.faces.iter().map(|f| f.stickers.clone()).collect()
    }

    pub fn apply_move(&mut self, move_struct: Move) -> Result<(), String> {
        let move_with_context = if move_struct.rotation_context.is_none() {
            move_struct.with_context(self)
        } else {
            move_struct
        };

        self.history.push(move_with_context.clone());

        let relative_move = move_with_context.to_frame(ReferenceFrame::Relative)?;

        self.perform_rotation(
            relative_move.axis,
            relative_move.start_layer,
            relative_move.depth,
            relative_move.direction,
        );

        Ok(())
    }

    pub fn rotation_from_normalized(&self) -> RotationMap {
        // Define all 8 corners and their sticker indices on respective faces
        // (FaceIndex, Row, Col)
        let corners = [
            // U-F-R
            vec![
                (0, self.size - 1, self.size - 1),
                (2, 0, self.size - 1),
                (3, 0, 0),
            ],
            // U-F-L
            vec![(0, self.size - 1, 0), (2, 0, 0), (1, 0, self.size - 1)],
            // U-B-R
            vec![(0, 0, self.size - 1), (4, 0, 0), (3, 0, self.size - 1)],
            // U-B-L
            vec![(0, 0, 0), (4, 0, self.size - 1), (1, 0, 0)],
            // D-F-R
            vec![
                (5, 0, self.size - 1),
                (2, self.size - 1, self.size - 1),
                (3, self.size - 1, 0),
            ],
            // D-F-L
            vec![
                (5, 0, 0),
                (2, self.size - 1, 0),
                (1, self.size - 1, self.size - 1),
            ],
            // D-B-R
            vec![
                (5, self.size - 1, self.size - 1),
                (4, self.size - 1, 0),
                (3, self.size - 1, self.size - 1),
            ],
            // D-B-L
            vec![
                (5, self.size - 1, 0),
                (4, self.size - 1, self.size - 1),
                (1, self.size - 1, 0),
            ],
        ];

        for sticker_refs in corners.iter() {
            let colors: Vec<Color> = sticker_refs
                .iter()
                .map(|&(f, r, c)| self.faces[f].stickers[r * self.size + c])
                .collect();

            if colors.contains(&Color::White)
                && colors.contains(&Color::Green)
                && colors.contains(&Color::Red)
            {
                let mut map = RotationMap::identity(self.size);
                for (i, &col) in colors.iter().enumerate() {
                    let face_idx = sticker_refs[i].0;
                    match col {
                        Color::White => map.up = face_idx,
                        Color::Green => map.front = face_idx,
                        Color::Red => map.right = face_idx,
                        _ => {}
                    }
                }
                return map;
            }
        }

        panic!("Invalid cube state: Could not find W-G-R corner for orientation");
    }

    fn perform_rotation(&mut self, axis: Axis, start_layer: usize, depth: usize, dir: Direction) {
        let rotations = match dir {
            Direction::Clockwise => 1,
            Direction::Double => 2,
            Direction::CounterClockwise => 3,
        };

        for _ in 0..rotations {
            for i in 0..depth {
                self.rotate_once(axis, start_layer + i);
            }
        }
    }

    fn rotate_once(&mut self, axis: Axis, layer: usize) {
        if layer == 0 {
            match axis {
                Axis::Y => self.rotate_face_cw(0),
                Axis::Z => self.rotate_face_cw(2),
                Axis::X => self.rotate_face_cw(3),
            }
        } else if layer == self.size - 1 {
            match axis {
                Axis::Y => self.rotate_face_ccw(5),
                Axis::Z => self.rotate_face_ccw(4),
                Axis::X => self.rotate_face_ccw(1),
            }
        }

        let (faces, indices) = self.get_ring_indices(axis, layer);
        self.cycle_stickers(&faces, &indices);
    }

    fn rotate_face_cw(&mut self, face_idx: usize) {
        let mut new_stickers = self.faces[face_idx].stickers.clone();
        for row in 0..self.size {
            for col in 0..self.size {
                new_stickers[col * self.size + (self.size - 1 - row)] =
                    self.faces[face_idx].stickers[row * self.size + col];
            }
        }
        self.faces[face_idx].stickers = new_stickers;
    }

    fn rotate_face_ccw(&mut self, face_idx: usize) {
        for _ in 0..3 {
            self.rotate_face_cw(face_idx);
        }
    }

    fn get_ring_indices(&self, axis: Axis, layer: usize) -> ([usize; 4], Vec<Vec<usize>>) {
        let row_indices = |r: usize| (r * self.size..(r + 1) * self.size).collect::<Vec<_>>();
        let col_indices = |c: usize| {
            (0..self.size)
                .map(|i| i * self.size + c)
                .collect::<Vec<_>>()
        };
        let rev = |mut v: Vec<usize>| {
            v.reverse();
            v
        };

        match axis {
            Axis::Y => {
                let faces = [2, 1, 4, 3];
                let idx = row_indices(layer);
                (
                    faces,
                    vec![idx.clone(), idx.clone(), idx.clone(), idx.clone()],
                )
            }
            Axis::X => {
                let f_idx = col_indices(self.size - 1 - layer);
                let u_idx = col_indices(self.size - 1 - layer);
                let b_idx = rev(col_indices(layer));
                let d_idx = col_indices(self.size - 1 - layer);

                ([2, 0, 4, 5], vec![f_idx, u_idx, b_idx, d_idx])
            }
            Axis::Z => (
                [0, 3, 5, 1],
                vec![
                    row_indices(self.size - 1 - layer),
                    col_indices(layer),
                    rev(row_indices(layer)),
                    rev(col_indices(self.size - 1 - layer)),
                ],
            ),
        }
    }

    fn cycle_stickers(&mut self, faces: &[usize; 4], indices: &[Vec<usize>]) {
        let n = indices[0].len();
        let s0: Vec<Color> = indices[0]
            .iter()
            .map(|&i| self.faces[faces[0]].stickers[i])
            .collect();
        let s1: Vec<Color> = indices[1]
            .iter()
            .map(|&i| self.faces[faces[1]].stickers[i])
            .collect();
        let s2: Vec<Color> = indices[2]
            .iter()
            .map(|&i| self.faces[faces[2]].stickers[i])
            .collect();
        let s3: Vec<Color> = indices[3]
            .iter()
            .map(|&i| self.faces[faces[3]].stickers[i])
            .collect();

        for i in 0..n {
            self.faces[faces[1]].stickers[indices[1][i]] = s0[i];
            self.faces[faces[2]].stickers[indices[2][i]] = s1[i];
            self.faces[faces[3]].stickers[indices[3][i]] = s2[i];
            self.faces[faces[0]].stickers[indices[0][i]] = s3[i];
        }
    }
}
