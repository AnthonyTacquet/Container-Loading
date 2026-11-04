use crate::globals::orientation::Orientation;

pub enum TaskType {
    Move { units: i32 },
    Face { orientation: Orientation },
    Load,
    Unload,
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