use crate::cube::Cube;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Clockwise,
    CounterClockwise,
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceFrame {
    Relative,
    Normalized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RotationMap {
    // Maps Normalized Face -> Physical Face Index
    pub up: usize,
    pub front: usize,
    pub right: usize,
    pub size: usize,
}

impl RotationMap {
    pub fn identity(size: usize) -> Self {
        Self {
            up: 0,
            front: 2,
            right: 4,
            size,
        }
    }
}

fn axis_from_face(face_idx: usize) -> (Axis, i8) {
    match face_idx {
        0 => (Axis::Y, 1),
        1 => (Axis::X, -1),
        2 => (Axis::Z, 1),
        3 => (Axis::X, 1),
        4 => (Axis::Z, -1),
        5 => (Axis::Y, -1),
        _ => panic!("Invalid face index"),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    pub axis: Axis,
    pub start_layer: usize,
    pub depth: usize,
    pub direction: Direction,
    pub reference_frame: ReferenceFrame,
    pub rotation_context: Option<RotationMap>,
    pub size: usize,
}

impl Move {
    pub fn new(
        axis: Axis,
        start_layer: usize,
        depth: usize,
        direction: Direction,
        reference_frame: ReferenceFrame,
        size: usize,
    ) -> Self {
        Self {
            axis,
            start_layer,
            depth,
            direction,
            reference_frame,
            rotation_context: None,
            size,
        }
    }

    pub fn from_notation(input: &str, frame: ReferenceFrame, size: usize) -> Result<Self, String> {
        let input = input.trim();
        if input.is_empty() {
            return Err("Empty move string".to_string());
        }

        let mut chars = input.chars();
        let first_char = chars.next().unwrap();

        let (layer_count, move_char, remaining) = if first_char.is_digit(10) {
            let num_str = first_char.to_string();
            // Assuming single digit for now for simplicity, strict notation
            let actual_move_char = chars.next().ok_or("Invalid move format")?;
            (
                num_str.parse::<usize>().unwrap(),
                actual_move_char,
                chars.as_str(),
            )
        } else {
            (1, first_char, chars.as_str())
        };

        let is_wide =
            remaining.starts_with('w') || (layer_count > 1 && !remaining.starts_with('w'));

        let suffix_idx = if remaining.starts_with('w') { 1 } else { 0 };
        let modifier_str = &remaining[suffix_idx..];

        let direction = match modifier_str {
            "" => Direction::Clockwise,
            "'" => Direction::CounterClockwise,
            "2" | "2'" => Direction::Double,
            _ => return Err(format!("Invalid modifier: {}", modifier_str)),
        };

        let (axis, start_layer, depth) = match move_char {
            'R' => (
                Axis::X,
                0,
                if is_wide {
                    if layer_count > 1 { layer_count } else { 2 }
                } else {
                    1
                },
            ),
            'L' => (
                Axis::X,
                size - 1,
                if is_wide {
                    if layer_count > 1 { layer_count } else { 2 }
                } else {
                    1
                },
            ),
            'U' => (
                Axis::Y,
                0,
                if is_wide {
                    if layer_count > 1 { layer_count } else { 2 }
                } else {
                    1
                },
            ),
            'D' => (
                Axis::Y,
                size - 1,
                if is_wide {
                    if layer_count > 1 { layer_count } else { 2 }
                } else {
                    1
                },
            ),
            'F' => (
                Axis::Z,
                0,
                if is_wide {
                    if layer_count > 1 { layer_count } else { 2 }
                } else {
                    1
                },
            ),
            'B' => (
                Axis::Z,
                size - 1,
                if is_wide {
                    if layer_count > 1 { layer_count } else { 2 }
                } else {
                    1
                },
            ),
            // Slice moves M, E, S could be added here
            'u' => (Axis::Y, 0, 2),
            'r' => (Axis::X, 0, 2),
            'l' => (Axis::X, size - 1, 2),
            'f' => (Axis::Z, 0, 2),
            'b' => (Axis::Z, size - 1, 2),
            'd' => (Axis::Y, size - 1, 2),
            _ => return Err(format!("Unknown move character: {}", move_char)),
        };

        // Adjust for "inverse" axes (L, D, B are usually opposite to R, U, F)
        // In our Axis definition:
        // X: R is 0 (start). L is size-1.
        // BUT, R turns X+. L turns X-.
        // So L Clockwise = X CounterClockwise.
        let ref_direction = match move_char {
            'L' | 'D' | 'B' | 'l' | 'd' | 'b' => match direction {
                Direction::Clockwise => Direction::CounterClockwise,
                Direction::CounterClockwise => Direction::Clockwise,
                Direction::Double => Direction::Double,
            },
            _ => direction,
        };

        Ok(Self {
            axis,
            start_layer,
            depth,
            direction: ref_direction,
            reference_frame: frame,
            rotation_context: None,
            size,
        })
    }

    pub fn with_context(mut self, cube: &Cube) -> Self {
        self.rotation_context = Some(cube.rotation_from_normalized());
        self
    }

    pub fn to_frame(&self, target_frame: ReferenceFrame) -> Result<Move, String> {
        if self.reference_frame == target_frame {
            return Ok(self.clone());
        }

        let context = self
            .rotation_context
            .as_ref()
            .ok_or("No rotation context available")?;

        match (self.reference_frame, target_frame) {
            (ReferenceFrame::Normalized, ReferenceFrame::Relative) => {
                let (target_axis, target_sign) = match self.axis {
                    Axis::Y => axis_from_face(context.up),
                    Axis::Z => axis_from_face(context.front),
                    Axis::X => axis_from_face(context.right),
                };

                let new_start = if target_sign > 0 {
                    self.start_layer
                } else {
                    self.size - (self.start_layer + self.depth)
                };

                let new_dir = if target_sign > 0 {
                    self.direction
                } else {
                    match self.direction {
                        Direction::Clockwise => Direction::CounterClockwise,
                        Direction::CounterClockwise => Direction::Clockwise,
                        Direction::Double => Direction::Double,
                    }
                };

                Ok(Move {
                    axis: target_axis,
                    start_layer: new_start,
                    depth: self.depth,
                    direction: new_dir,
                    reference_frame: ReferenceFrame::Relative,
                    rotation_context: self.rotation_context.clone(),
                    size: self.size,
                })
            }
            (ReferenceFrame::Relative, ReferenceFrame::Normalized) => {
                let (phys_up_axis, phys_up_sign) = axis_from_face(context.up);
                let (phys_front_axis, phys_front_sign) = axis_from_face(context.front);
                let (phys_right_axis, phys_right_sign) = axis_from_face(context.right);

                let (norm_axis, relative_sign) = if self.axis == phys_up_axis {
                    (Axis::Y, phys_up_sign)
                } else if self.axis == phys_front_axis {
                    (Axis::Z, phys_front_sign)
                } else if self.axis == phys_right_axis {
                    (Axis::X, phys_right_sign)
                } else {
                    return Err("Could not map physical axis to normalized axis".to_string());
                };

                let new_start = if relative_sign > 0 {
                    self.start_layer
                } else {
                    self.size - (self.start_layer + self.depth)
                };

                let new_dir = if relative_sign > 0 {
                    self.direction
                } else {
                    match self.direction {
                        Direction::Clockwise => Direction::CounterClockwise,
                        Direction::CounterClockwise => Direction::Clockwise,
                        Direction::Double => Direction::Double,
                    }
                };

                Ok(Move {
                    axis: norm_axis,
                    start_layer: new_start,
                    depth: self.depth,
                    direction: new_dir,
                    reference_frame: ReferenceFrame::Normalized,
                    rotation_context: self.rotation_context.clone(),
                    size: self.size,
                })
            }
            _ => Ok(self.clone()),
        }
    }

    pub fn notation(&self, target_frame: ReferenceFrame) -> String {
        let target_move = match self.to_frame(target_frame) {
            Ok(m) => m,
            Err(_) => return "Invalid".to_string(), // Fallback
        };

        let (base_char, is_inv_axis) = match (target_move.axis, target_move.start_layer) {
            (Axis::Y, 0) => ('U', false),
            (Axis::Y, l) if l == self.size - 1 => ('D', true),
            (Axis::X, 0) => ('R', false),
            (Axis::X, l) if l == self.size - 1 => ('L', true),
            (Axis::Z, 0) => ('F', false),
            (Axis::Z, l) if l == self.size - 1 => ('B', true),
            _ => {
                return format!(
                    "?{:?}L{}D{}",
                    target_move.axis, target_move.start_layer, target_move.depth
                );
            }
        };

        let notation_dir = if is_inv_axis {
            match target_move.direction {
                Direction::Clockwise => Direction::CounterClockwise,
                Direction::CounterClockwise => Direction::Clockwise,
                Direction::Double => Direction::Double,
            }
        } else {
            target_move.direction
        };

        let modifier = match notation_dir {
            Direction::Clockwise => "",
            Direction::CounterClockwise => "'",
            Direction::Double => "2",
        };

        format!("{}{}", base_char, modifier)
    }
}
