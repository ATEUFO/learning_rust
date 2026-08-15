use clap::Parser;
pub mod schedule_manager;

#[derive(Parser, Debug)]
#[command("0.0.1",
"This is a simple schedule manager", 
long_about = "You can use this program to manage your task, you can do the crud opération in the cli")
]
struct Cli {
    name: Option<Sring>
}

fn parser()
{
    
}