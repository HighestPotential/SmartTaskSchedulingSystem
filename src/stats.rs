use crate::{task_datst::Task, tasks_logic::Tasks};

// For commands like: stats; keep current day
pub struct Stats {
    pub day: i32,
}

impl Stats {
    pub fn new() -> Self {
        Stats { day: 1 }
    }

    pub fn print_stats(&self, tasks: &Tasks) -> Result<(), String> {
        let tasks_total_len = tasks.to_do.len() + tasks.done.len();
        let done_tasks_len = tasks.done.len();

        if tasks_total_len == 0 {
            return Err("No tasks found".to_string());
        }

        let pending_tasks_len = tasks.to_do.len();

        let time_accuracy = if done_tasks_len == 0 {
            0.0
        } else {
            let mut accuracy_sum: f64 = 0.0;

            for done_task in &tasks.done {
                accuracy_sum +=
                    self.calculate_accuracy(done_task.time_estimation, done_task.duration);
            }

            accuracy_sum / done_tasks_len as f64
        };

        let time_accuracy_percentage = (time_accuracy * 100.0).round() as i32;

        println!(
            "Day {}: {} completed, {} pending",
            self.day, done_tasks_len, pending_tasks_len
        );
        println!(
            "Time accuracy: {}% *more time spend has bigger negative impact",
            time_accuracy_percentage
        );

        Ok(())
    }

    pub fn next_day(&mut self, tasks: &mut Tasks) {
        self.day = self.day + 1;
        tasks.done = vec![];
    }

    fn calculate_accuracy(&self, estimated: i32, actual: i32) -> f64 {
        if estimated <= 0 {
            return if actual <= 0 { 1.0 } else { 0.0 };
        }

        let ratio = actual as f64 / estimated as f64;

        // Better approach: inverse relationship
        if ratio <= 1.0 {
            // Took less or equal time - good accuracy
            ratio // 0.5 ratio = 50% accuracy, 1.0 ratio = 100% accuracy
        } else {
            // Took more time - penalize with inverse
            1.0 / ratio // 2.0 ratio = 50% accuracy, 4.0 ratio = 25% accuracy
        }
    }
}
