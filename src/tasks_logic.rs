//adding tasks;  remove task, tasks list

use crate::task_datst::Task;

#[derive(Clone)]
pub struct Tasks {
    pub to_do: Vec<Task>,
    pub done: Vec<Task>,
}

impl Tasks {
    pub fn new() -> Self {
        Tasks {
            to_do: vec![],
            done: vec![],
        }
    }

    pub fn add_task(&mut self, task: Task) {
        println!("ADDED: {}", &task);
        self.to_do.push(task);
    }

    pub fn remove_task_by_id(&mut self, id: usize) {
        let removed_task = self.to_do.remove(id);
        println!("REMOVED: {}", removed_task);
    }

    pub fn add_to_done_by_id(&mut self, id: usize, duration: i32) {
        let done_task = self.to_do.remove(id);
        println!("DONE: {}", &done_task);
        println!(
            "Took {}h longer then expected",
            (duration - done_task.time_estimation)
        );
        
        for task in self.to_do.iter_mut(){
            if task.dependency == done_task.dependency{
                task.dependency="None".to_string();
            }
        }

        self.done.push(Task {
            name: done_task.name,
            duration: duration,
            priority: done_task.priority,
            time_estimation: done_task.time_estimation,
            dependency: "none".to_string(),
        });
    }

    pub fn print_to_do_tasks(&mut self) {
        println!("TO DO:");
        for (i, task) in self.to_do.iter().enumerate() {
            println!("ID {}: {}", i, task);
        }
    }

    pub fn print_done_tasks(&mut self) {
        println!("DONE:");
        for (i, task) in self.done.iter().enumerate() {
            println!("ID {}: {}", i, task);
        }
    }

    pub fn get_done_tasks_mut_ref(&mut self) -> &mut Vec<Task> {
        &mut self.done
    }

    pub fn get_to_do_tasks_mut_ref(&mut self) -> &mut Vec<Task> {
        &mut self.to_do
    }
}
