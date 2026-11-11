use crate::globals::orientation::{orientation_to_direction, Orientation};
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

    pub fn get_type(&self) -> &TaskType {
        &self.task_type
    }

    pub fn get_t(self) -> i32 {
        self.t
    }

    pub fn to_output_string(&self) -> String {
        match self.task_type {
            TaskType::Move { units } => format!("{} move {}", self.t, units),
            TaskType::Face { orientation } => {
                format!("{} face {}", self.t, orientation_to_direction(orientation))
            }
            TaskType::Load => format!("{} load", self.t),
            TaskType::Unload => format!("{} unload", self.t),
        }
    }
}

impl fmt::Debug for Task {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Task(t={}, {})", self.t, self.task_type)
    }
}