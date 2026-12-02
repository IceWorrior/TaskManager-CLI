use chrono::{Local, NaiveDate};
use serde::{Serialize,Deserialize};

#[derive(Debug)]
#[derive(Serialize,Deserialize)]
pub struct Task{
    pub name: String,
    pub id: u8,
    pub time: NaiveDate,
    pub end_time: NaiveDate,
}

impl Task{
    pub fn new(name:String,id:u8,end_time:NaiveDate) -> Result<Self,String>{
        
        if name.is_empty(){
            return Err(String::from("name is empty"));
        }

        Ok(
            Self{
            
                name,
                id,
                time:Local::now().date_naive(),
                end_time,
        })
    }
}