use core::task;

use super::stats::Stats;
use super::task_datst;
use super::tasks_logic;
use crate::scheduler::PriorityScheduler;
use crate::scheduler::Scheduler;
use crate::task_datst::Priority;
use task_datst::Task;
use tasks_logic::Tasks;
pub enum Command {
    Add,
    List,
    Remove,
    Complete,
    Statss,
    SmartSceduling,
    NextDay,
}

impl Command {
    pub fn command_entrypoint(
        user_input: String,
        tasks: &mut Tasks,
        stats: &mut Stats,
    ) -> Result<(), String> {
        let mut separated_input: Vec<&str> = user_input.trim().split(' ').collect();
        let separated_args: Vec<String> = separated_input[1..separated_input.len()]
            .iter()
            .map(|s| s.to_string())
            .collect();
        match separated_input[0] {
            "add" => {
                //call add function

                Self::add_entrypoint(&separated_args, tasks)
            }
            "list" => {
                //call list function
                Self::list_entrypoint(tasks)
            }
            "remove" => {
                //call remove function
                Self::remove_entrypoint(&separated_args, tasks)
            }
            "complete" => {
                //call complete function
                Self::complete_entrypoint(&separated_args, tasks)
            }
            "stats" => {
                //call stats function
                Self::stats_entrypoint(stats, tasks)
            }
            "schedule" => {
                //call smart_sceduling function
                Self::smart_scheduling_entrypoint(&separated_args, tasks)
            }
            "next-day" => {
                //call next_day function
                Self::next_day_entrypoint(stats, tasks)
            }
            _ => Err(format!("Unknown command: {}", separated_input[0])),
        }
    }

    fn add_entrypoint(separated_user_input: &[String], tasks: &mut Tasks) -> Result<(), String> {
        //task name
        let name: String = separated_user_input[0]
            .trim_start_matches('"')
            .trim_end_matches('"')
            .to_string();

        let priority: Priority = match separated_user_input[2].as_str() {
            "high" => Priority::High,
            "low" => Priority::Low,
            "medium" => Priority::Medium,
            _ => return Err(format!("Wrong Priority input: {}", separated_user_input[2])),
        };

        let estimation_str = separated_user_input[4]
            .strip_suffix('h')
            .ok_or_else(|| format!("Invalid time format: {}", separated_user_input[4]))?;

        let estimation_time = estimation_str
            .parse::<i32>()
            .map_err(|_| format!("Invalid number: {}", estimation_str))?;

        let task_name = separated_user_input[6]
            .trim_start_matches('"')
            .trim_end_matches('"')
            .to_string();

        let new_task = Task::new(name, -1, priority, estimation_time, task_name);
        tasks.add_task(new_task);

        Ok(())
    }

    fn list_entrypoint(tasks: &mut Tasks) -> Result<(), String> {
        tasks.print_to_do_tasks();
        tasks.print_done_tasks();
        Ok(())
    }
    fn remove_entrypoint(separated_user_input: &[String], tasks: &mut Tasks) -> Result<(), String> {
        let tasks_vec = &tasks.to_do;
        let name_to_search = separated_user_input[0]
            .trim_start_matches('"')
            .trim_end_matches('"')
            .to_string();

        let mut index_to_delete = -1;

        for (i, task) in tasks_vec.iter().enumerate() {
            if task.name == name_to_search {
                index_to_delete = i as i32;
            }
        }
        if index_to_delete == -1 {
            return Err("the item name is not found in the to_do list".to_string());
        }

        tasks.to_do.remove(index_to_delete as usize);
        Ok(())
    }

    fn complete_entrypoint(
        separated_user_input: &[String],
        tasks: &mut Tasks,
    ) -> Result<(), String> {
        let index = separated_user_input[0]
            .parse::<usize>()
            .map_err(|_| format!("Invalid ID number: {}", separated_user_input[0]))?;

        if index < 0 {
            return Err("the item name is not found in the to_do list".to_string());
        }

        let time_str = separated_user_input[2]
            .strip_suffix('h')
            .ok_or_else(|| format!("Invalid time format: {}", separated_user_input[2]))?;

        let time = time_str
            .parse::<i32>()
            .map_err(|_| format!("Invalid number: {}", time_str))?;

        tasks.add_to_done_by_id(index, time);
        Ok(())
    }

    fn stats_entrypoint(stats: &mut Stats, tasks: &mut Tasks) -> Result<(), String> {
        stats.print_stats(tasks)
    }

    fn next_day_entrypoint(stats: &mut Stats, tasks: &mut Tasks) -> Result<(), String> {
        stats.next_day(tasks);
        Ok(())
    }

    fn smart_scheduling_entrypoint(
        separated_user_input: &[String],
        tasks: &mut Tasks,
    ) -> Result<(), String> {
        let time_str = separated_user_input[1]
            .strip_suffix('h')
            .ok_or_else(|| format!("Invalid time format: {}", separated_user_input[1]))?;
        let time_available = time_str
            .parse::<i32>()
            .map_err(|_| format!("Invalid number: {}", time_str))?;

        // Check if --simple flag is present
        match separated_user_input.get(2) {
            Some(flag) if flag == "--simple" => {
                let mut new_scheduler = PriorityScheduler::new();
                new_scheduler.schedule(&tasks.to_do, time_available)
                
            }
            Some(flag) => Err(format!("Unknown flag: {}", flag)),
            None => Err("Missing scheduling algorithm flag".to_string()),
        }
    }
}
