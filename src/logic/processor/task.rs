use crate::globals::orientation::Orientation;
use std::fmt;
use std::fmt::Formatter;

pub enum TaskType {
    Move { units: i32 },
    Face { orientation: Orientation },
    Load,
    Unload,
}

impl fmt::Display for TaskType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            TaskType::Move { units } => write!(f, "move {}", units),
            TaskType::Face { orientation } => write!(f, "face {:?}", orientation),
            TaskType::Load => write!(f, "load"),
            TaskType::Unload => write!(f, "unload"),
        }
    }
}

pub struct Task {
    t: i32,
    task_type: TaskType,
}

impl Task {
    pub fn new(t: i32, task_type: TaskType) -> Task {
        Task { t, task_type }
    }
}

impl fmt::Debug for Task {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Task(t={}, {})", self.t, self.task_type)
    }
}