use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
// importing the json package
// use serde_json::{Value, Result, json};
use chrono::{ NaiveDate, prelude::*};
//impoting the edit file package
use std::path::PathBuf;

// structure de donné de chaque taches
#[derive(Serialize, Deserialize)]
struct TaskItem
{
    name:String,
    date:NaiveDate, 
    completed_date:NaiveDate,
    status:bool,
}




// user commande, parameter and atributes 
#[derive(Parser, Debug)]
#[command(version="0.0.1",
about="This is a simple schedule manager", 
long_about = "You can use this program to manage your task, you can do the crud opération in the cli")
]
struct Cli {
    #[arg(short='n', long="name")]
    name: Option<String>

    
}

// list of all the commands on ower applications
#[derive(Subcommand)]
enum Commands {

    /* read the task 
    1. read all the task
    */ 
    
    // the create commande


    // the delete commande 
    // the udate commande
}

// crud methodes
// adding a task
// fn add_task(TaskItem { name, date, completed_date, status }: TaskItem)->Result<()>{
//      task: Value = json({
        
//         "name":name,
//         "date":date,
//         "completed_date":completed_date, 
//         "status":status

//     });
//     print!( task::toString);    
// }

// deleting task
// fn delete_task(id:u16){}
// diplaying the task
// fn display_task(task_name:String){}


fn main()
{
    // uploading the path 
    let mut path = PathBuf::from("data/task");
    // path.set_extension(extension);
    if let Some(name)= Cli::parse().name.as_deref()
    {
        print!("Hello, {name}!");

    }
    return;
}