use super::task_datst::Task;
use crate::{scheduler, task_datst::Priority, tasks_logic::Tasks};
use std::collections::HashMap;

pub trait Scheduler {
    fn schedule(&mut self, todo_tasks: &[Task], time: i32) -> Result<(), String>;
}

pub struct PriorityScheduler {
    pub scheduled_tasks: HashMap<String, Task>,
}

impl Scheduler for PriorityScheduler {
    fn schedule(&mut self, todo_tasks: &[Task], mut time: i32) -> Result<(), String> {
        let mut owned_task_vector = todo_tasks.to_vec();
        self.sort_tasks_by_priority(&mut owned_task_vector);
        let mut output_index = 0;

        while time > 0 {
            let time_start = time;

            for (index, task) in owned_task_vector.iter_mut().enumerate() {
                // Your scheduling logic here
                if task.has_dependency() && time - task.time_estimation >= 0 {
                    if self.scheduled_tasks.contains_key(&task.dependency) {
                        self.scheduled_tasks.insert(task.name.clone(), task.clone());
                        time = time - task.time_estimation;
                        if time >= 0 {
                            PriorityScheduler::print_task(task, output_index);
                            output_index += 1;
                        }
                        owned_task_vector.remove(index);
                        break;
                    }
                } else if time - task.time_estimation >= 0 && !task.has_dependency() {
                    time = time - task.time_estimation;
                    self.scheduled_tasks.insert(task.name.clone(), task.clone());
                    
                    if time >= 0 {
                        PriorityScheduler::print_task(task, output_index);
                        output_index += 1;
                    }
                    owned_task_vector.remove(index);
                    break;
                }
            }

            if time_start == time {
                println!("No more task to do available, time left: {}", time);
                break;
            }
        }

        Ok(())
    }
}

impl PriorityScheduler {
    pub fn new() -> Self {
        PriorityScheduler {
            scheduled_tasks: HashMap::new(),
        }
    }

    fn print_task(task: &Task, index: usize) {
        // Convert priority to string
        let priority_str = match task.priority {
            Priority::High => "HIGH",
            Priority::Medium => "MED",
            Priority::Low => "LOW",
        };

        // Determine status based on dependency 
        let status = if !task.has_dependency() {
            "PENDING".to_string()
        } else {
            format!("BLOCKED BY #{}", task.dependency)
        };

        // Print in the required format
        println!(
            "{}. [{}] {} ({}h) {}",
            index, priority_str, task.name, task.time_estimation, status
        );
    }
    pub fn sort_tasks_by_priority(&self, tasks: &mut Vec<Task>) {
        tasks.sort_by(|a, b| b.priority.to_numeric().cmp(&a.priority.to_numeric()));
    }
}
