mod Operations;
mod Task;

use chrono::{Local, NaiveDate};
use std::io;

fn main() {
    use crate::Task::*;
    let mut tasks: Vec<Result<Task, String>> = Vec::new();

    while true {
        println!("Enter 1 to create new task and 0 to exit: ");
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

                let name = input.to_string();

                let mut input = String::new();
                println!("Enter the date the task should be completed: ");
                io::stdin().read_line(&mut input).unwrap();

                let end_date = NaiveDate::parse_from_str(input.trim(), "%d/%m/%Y").unwrap();

                let id = (tasks.len() + 1) as u8;

                let task = Task::new(name, id, end_date);
                let task = task.unwrap();
                use crate::Operations::create;
                create(task, &mut tasks);
            }

            0 => break,
            _ => println!("invalid value")
        }
    }

    
    println!("Current Tasks:\n");
    use crate::Operations::show;
    show(&mut tasks);

    use crate::Operations::update;
    println!("Searching for Id 1:");
    update(3,&tasks);
}

fn update(){
   
}
