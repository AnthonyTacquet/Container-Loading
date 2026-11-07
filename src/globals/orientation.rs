#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    North,
    East,
    South,
    West,
    Horizontal,
    Vertical,
}

pub fn flip_orientation(orientation: Orientation) -> Orientation {
    match orientation {
        Orientation::North => Orientation::South,
        Orientation::South => Orientation::North,
        Orientation::East => Orientation::West,
        Orientation::West => Orientation::East,
        Orientation::Horizontal => Orientation::Horizontal,
        Orientation::Vertical => Orientation::Vertical,
    }
}