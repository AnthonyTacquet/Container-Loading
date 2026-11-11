use crate::globals::orientation;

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

pub fn orientation_to_direction(orientation: Orientation) -> String {
    match orientation  {
        Orientation::North => String::from("up"),
        Orientation::East => String::from("right"),
        Orientation::South => String::from("down"),
        Orientation::West => String::from("left"),
        Orientation::Horizontal => String::from("horizontal"),
        Orientation::Vertical => String::from("vertical"),
    }
}

pub fn orientation_to_axis_direction(orientation: Orientation) -> Orientation {
    match orientation {
        Orientation::North => Orientation::Vertical,
        Orientation::South => Orientation::Vertical,
        Orientation::East => Orientation::Horizontal,
        Orientation::West => Orientation::Horizontal,
        Orientation::Horizontal => Orientation::Horizontal,
        Orientation::Vertical => Orientation::Vertical,
    }
}