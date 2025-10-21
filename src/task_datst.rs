//datastructure for tasks, output impl.
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Priority {
    High,
    Medium,
    Low,
}
#[derive(Clone)]
pub struct Task {
    pub name: String,
    pub duration: i32,
    pub priority: Priority,
    pub time_estimation: i32,
    pub dependency: String,
}

impl Priority {
    pub fn to_numeric(&self) -> u8 {
        match self {
            Priority::High => 3,
            Priority::Medium => 2,
            Priority::Low => 1,
        }
    }
}

impl Task {
    pub fn new(
        name: String,
        duration: i32,
        priority: Priority,
        time_estimation: i32,
        dependency: String,
    ) -> Self {
        Task {
            name: name,
            duration: duration,
            priority: priority,
            time_estimation: time_estimation,
            dependency: dependency,
        }
    }

    pub fn has_dependency(&self) -> bool {
        self.dependency != "None".to_string()
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Print priority as abbreviation
        let priority_str = match self.priority {
            Priority::High => "HIGH",
            Priority::Medium => "MED",
            Priority::Low => "LOW",
        };

        // Print basic task info
        write!(
            f,
            "[{}] {} ({}h)  - BLOCKED BY {} ",
            priority_str, self.name, self.time_estimation, self.dependency
        )?;

        Ok(())
    }
}
