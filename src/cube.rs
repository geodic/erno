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

    pub fn state(&self) -> Vec<Vec<Color>> {
        self.faces
            .iter()
            .map(|face| face.stickers.clone())
            .collect()
    }

    pub fn normalized(&self) -> Self {
        let map = self.rotation_from_normalized();
        let mut temp_cube = self.clone();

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

        let map = temp_cube.rotation_from_normalized();
        match map.front {
            2 => {}
            3 => {
                temp_cube.perform_rotation(Axis::Y, 0, self.size, Direction::CounterClockwise);
            }
            4 => {
                temp_cube.perform_rotation(Axis::Y, 0, self.size, Direction::Double);
            }
            1 => {
                temp_cube.perform_rotation(Axis::Y, 0, self.size, Direction::Clockwise);
            }
            _ => {}
        }

        temp_cube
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
                .map(|&(face_idx, row, col)| self.faces[face_idx].stickers[row * self.size + col])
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

    fn perform_rotation(
        &mut self,
        axis: Axis,
        start_layer: usize,
        depth: usize,
        direction: Direction,
    ) {
        let rotations = match direction {
            Direction::Clockwise => 3,
            Direction::Double => 2,
            Direction::CounterClockwise => 1,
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
                Axis::X => self.rotate_face_ccw(1),
                Axis::Y => self.rotate_face_ccw(5),
                Axis::Z => self.rotate_face_ccw(2),
            }
        } else if layer == self.size - 1 {
            match axis {
                Axis::X => self.rotate_face_cw(3),
                Axis::Y => self.rotate_face_cw(0),
                Axis::Z => self.rotate_face_cw(4),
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
        let row_indices = |row: usize| (row * self.size..(row + 1) * self.size).collect::<Vec<_>>();
        let col_indices = |col: usize| {
            (0..self.size)
                .map(|i| i * self.size + col)
                .collect::<Vec<_>>()
        };
        let reverse = |mut vec: Vec<usize>| {
            vec.reverse();
            vec
        };

        match axis {
            Axis::X => {
                let u_idx = col_indices(layer);
                let b_idx = reverse(col_indices(self.size - 1 - layer));
                let d_idx = col_indices(layer);
                let f_idx = col_indices(layer);

                ([0, 4, 5, 2], vec![u_idx, b_idx, d_idx, f_idx])
            }
            Axis::Y => {
                let idx = row_indices(self.size - 1 - layer);
                let faces = [2, 1, 4, 3];
                (
                    faces,
                    vec![idx.clone(), idx.clone(), idx.clone(), idx.clone()],
                )
            }
            Axis::Z => {
                let u_idx = reverse(row_indices(self.size - 1 - layer));
                let l_idx = col_indices(self.size - 1 - layer);
                let d_idx = row_indices(layer);
                let r_idx = reverse(col_indices(layer));

                ([0, 1, 5, 3], vec![u_idx, l_idx, d_idx, r_idx])
            }
        }
    }

    fn cycle_stickers(&mut self, faces: &[usize; 4], indices: &[Vec<usize>]) {
        let count = indices[0].len();
        let stickers_0: Vec<Color> = indices[0]
            .iter()
            .map(|&i| self.faces[faces[0]].stickers[i])
            .collect();
        let stickers_1: Vec<Color> = indices[1]
            .iter()
            .map(|&i| self.faces[faces[1]].stickers[i])
            .collect();
        let stickers_2: Vec<Color> = indices[2]
            .iter()
            .map(|&i| self.faces[faces[2]].stickers[i])
            .collect();
        let stickers_3: Vec<Color> = indices[3]
            .iter()
            .map(|&i| self.faces[faces[3]].stickers[i])
            .collect();

        for i in 0..count {
            self.faces[faces[1]].stickers[indices[1][i]] = stickers_0[i];
            self.faces[faces[2]].stickers[indices[2][i]] = stickers_1[i];
            self.faces[faces[3]].stickers[indices[3][i]] = stickers_2[i];
            self.faces[faces[0]].stickers[indices[0][i]] = stickers_3[i];
        }
    }
}

impl std::fmt::Display for Cube {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let size = self.size;
        let faces = &self.faces;

        let get_sticker = |face_idx: usize, row: usize, col: usize| -> &Color {
            &faces[face_idx].stickers[row * size + col]
        };

        // Top Face (0: Up/Top)
        for row in 0..size {
            write!(formatter, "{:width$}", "", width = (size * 2 + 1))?;

            for col in 0..size {
                write!(formatter, "{} ", get_sticker(0, row, col))?;
            }
            writeln!(formatter)?;
        }
        writeln!(formatter)?;

        // Middle Faces (1: Left, 2: Front, 3: Right, 4: Back)
        for row in 0..size {
            // Left (1)
            for col in 0..size {
                write!(formatter, "{} ", get_sticker(1, row, col))?;
            }
            write!(formatter, " ")?;

            // Front (2)
            for col in 0..size {
                write!(formatter, "{} ", get_sticker(2, row, col))?;
            }
            write!(formatter, " ")?;

            // Right (3)
            for col in 0..size {
                write!(formatter, "{} ", get_sticker(3, row, col))?;
            }
            write!(formatter, " ")?;

            // Back (4)
            for col in 0..size {
                write!(formatter, "{} ", get_sticker(4, row, col))?;
            }
            writeln!(formatter)?;
        }
        writeln!(formatter)?;

        // Bottom Face (5: Down/Bottom)
        for row in 0..size {
            write!(formatter, "{:width$}", "", width = (size * 2 + 1))?;
            for col in 0..size {
                write!(formatter, "{} ", get_sticker(5, row, col))?;
            }
            writeln!(formatter)?;
        }

        Ok(())
    }
}
