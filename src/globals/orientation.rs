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

pub fn turn_orientation(orientation: Orientation, is_left: bool) -> Option<Orientation> {
    match orientation  {
        Orientation::North => if is_left { Some(Orientation::West) } else { Some(Orientation::East) },
        Orientation::East => if is_left { Some(Orientation::North) } else { Some(Orientation::South) },
        Orientation::South => if is_left { Some(Orientation::East) } else { Some(Orientation::West) },
        Orientation::West => if is_left { Some(Orientation::South) } else { Some(Orientation::North) },
        _ => None,
    }
}