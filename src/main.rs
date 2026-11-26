mod Task;
fn main() {

   use crate::Task::Task;

   //let name = String::from("test");
   let name = String::new();
   let time = String::from("monday");
   let end_time = String::from("tuesday");
   let id:u8 = 1;

   let task1 = Task::new(name,id,time,end_time);

   println!("{:?}",task1);

}
