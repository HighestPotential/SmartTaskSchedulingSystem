mod commands_logic;
mod scheduler;
mod stats;
mod task_datst;
mod tasks_logic;
use std::io::{self, Write};
fn main() {
    println!("Welcome to Task Management System with Smart Scheduling! Type 'exit' to quit.");

    let mut tasks = tasks_logic::Tasks::new();
    let mut stats_obj = stats::Stats::new();

    loop {
        // Print prompt
        print!("> ");
        io::stdout().flush().unwrap(); // Make sure prompt appears immediately

        // Read user input
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_) => {
                // Remove newline character
                let command = input.trim();

                // Check for exit condition
                if command == "exit" {
                    println!("Goodbye!");
                    break;
                }
                match commands_logic::Command::command_entrypoint(
                    command.to_string(),
                    &mut tasks,
                    &mut stats_obj,
                ) {
                    Ok(()) => {
                        // Command executed successfully
                        // You might want to print a success message or do nothing
                    }
                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }
            Err(error) => {
                println!("Error reading input: {}", error);
                continue;
            }
        }
    }
}
