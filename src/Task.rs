#[derive(Debug)]
pub struct Task{
    pub name: String,
    pub id: u8,
    pub time: String,
    pub end_time: String,
}

impl Task{
    pub fn new(name:String,id:u8,time:String,end_time:String) -> Result<Task,String>{
        
        if name.is_empty(){
            return Err(String::from("name is empty"));
        }

        Ok(
            Task{
                name,
                id,
                time,
                end_time,
        })
    }
}