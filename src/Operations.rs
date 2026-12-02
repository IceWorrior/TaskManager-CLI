use crate::Task::Task;
use std::fs::File;
use std::io::Write;


pub fn create(task:Task, tasks:&mut Vec<Result<Task,String>>, file:&mut File){
    tasks.push(Ok(task));
    println!("Task created successfully");
    let j_task = serde_json::to_string_pretty(&tasks)
      .expect("failed to convert to json");
    writeln!(file,"{}", j_task).expect("failed to write");

    
}

pub fn show(tasks: &mut Vec<Result<Task,String>>){
    
    if tasks.is_empty(){
        println!("No Tasks!");
        std::process::exit(0);
    }
    
    for task in tasks{
       match task{
        Ok(task) =>  {
            println!("name: {}",task.name.trim());
            println!("Id: {}",task.id);
            println!("Date of creation: {}",task.time);
            println!("Date of completion: {}",task.end_time);
        }
        Err(error) => println!("problem in the task insertion.")
       }
    }
}

pub fn search(id: u8, tasks:&Vec<Result<Task,String>>){

    for task in tasks{
        match task{
            Ok(task) => {
            if id == task.id{
                println!("Id found!");
                println!("{:?}",task);
            }
            else{
                println!("Id not found!");
            }
        }
        Err(error) => println!("Invalid Id") 
        }
    }
}


pub fn delete(id: u8, tasks:&mut Vec<Result<Task,String>>){
    for i in 0..tasks.len(){
        if let Ok(task) = &tasks[i]{
            if task.id == id{
                tasks.remove(i);
                println!("Task removed!");
                break;
            }
        }
    }
}
