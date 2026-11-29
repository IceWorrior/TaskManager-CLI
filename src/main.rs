mod Task;

use std::io;
use chrono::{Local, NaiveDate};
fn main() {
   use crate::Task::Task;

   let mut tasks: Vec<Result<Task,_>> = Vec::new();

   let mut input = String::new();
   println!("Enter the name for the task: ");
   io::stdin().read_line(&mut input).expect("name is not entered!");

   let name = input.to_string();

   let mut input = String::new();
   println!("Enter the date the task should be completed: ");
   io::stdin().read_line(&mut input).unwrap();

   let end_date = NaiveDate::parse_from_str(input.trim(), "%d/%m/%Y").unwrap();

   let id = (tasks.len()+1) as u8;

   let task = Task::new(name,id,end_date);

   tasks.push(task);

   for t in tasks{
    println!("{:?}",t);
   }

}

fn update(){
   
}
