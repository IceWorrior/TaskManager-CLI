mod Operations;
mod Task;

use chrono::{Local, NaiveDate};
use std::io;
use std::fs::File;

fn main() {
    use crate::Task::*;
    let mut tasks: Vec<Result<Task, String>> = Vec::new();
    let mut file = File::options().append(true).open("Task.json").expect("failed to open file");

    while true {
        println!("Enter 1 to create new task and 0 to exit ");
        println!("Enter 2 to search a task and 3 to delete a task");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("error in reading");
        let choice:u8 = input.trim().parse().expect("error reading choice"); 
        match choice {
            1 => {
                let mut input = String::new();
                println!("Enter the name for the task: ");
                io::stdin()
                    .read_line(&mut input)
                    .expect("name is not entered!");

                let name = input.trim().to_string();

                let mut input = String::new();
                println!("Enter the date the task should be completed: ");
                io::stdin().read_line(&mut input).unwrap();

                let end_date = NaiveDate::parse_from_str(input.trim(), "%d/%m/%Y").unwrap();

                let id = (tasks.len() + 1) as u8;

                let task = Task::new(name, id, end_date);
                let task = task.unwrap();
                use crate::Operations::create;
                create(task, &mut tasks, &mut file);
            }

            2 =>{
                let mut input = String::new();
                println!("Enter the id for the task to search: ");
                io::stdin().read_line(&mut input).expect("error in reading");
                let input: u8 = input.trim().parse().expect("not valid number");
                use crate::Operations::search;
                println!("Searching for Id {}:",input);
                search(input,&tasks);
            }

            3 => {
                let mut input = String::new();
                println!("Enter the id for the task to search: ");
                io::stdin().read_line(&mut input).expect("error in reading");
                let input: u8 = input.trim().parse().expect("not valid number");
                use crate::Operations::delete;
                delete(input, &mut tasks);
            }

            0 => break,
            _ => println!("invalid value")
        }
    }

    
    println!("Current Tasks:\n");
    use crate::Operations::show;
    show(&mut tasks);

    
}