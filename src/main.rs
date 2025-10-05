use clap::{Parser, Subcommand};
use std::fs::OpenOptions;
use std::io::BufReader;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add {
        #[arg(short,long)]
        title : String
    },
    Delete {
        #[arg(short,long)]
        id : usize
    },
    List,
    Done {
        #[arg(short,long)]
        id : usize
    }
}

#[derive(serde::Deserialize,serde::Serialize)]
struct Todo {
    id: usize,
    title : String,
    done : bool
}

fn main() {
    let args = Cli::parse();

    let reader_file = OpenOptions::new().read(true).open("todos.json");

    let mut todos: Vec<Todo> = match reader_file {
        Ok(file) => {
            let reader = BufReader::new(file);
            serde_json::from_reader(reader).unwrap_or_else(|_| vec![])
        }
        Err(_) => vec![],
    };

    let max = todos.iter().map(|t| t.id).max();
    let new_id;

    match max {
        Some(n) => new_id = n,
        None => new_id = 0,
    }

    match args.command {
        Commands::Add { title } => {
            let todo = Todo {
                id : new_id + 1,
                title : title,
                done : false
            };
            todos.push(todo);
        },
        Commands::Delete { id } => {
            todos = todos.into_iter().filter(|t| t.id != id).collect();
        },
        Commands::List => {
            for t in &todos {
                let status = if t.done == false {"Not done."} else {"Done."};
                println!("{} - {} - {}",t.id,t.title,status);
            }
        },
        Commands::Done { id } => {
            for t in &mut todos {
                if t.id == id {
                    t.done = true;
                }
            }
        }
    }

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("todos.json")
        .expect("can't open file for writing.");

    let _ = serde_json::to_writer_pretty(&mut file, &todos);
}
