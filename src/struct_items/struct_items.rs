use clap::Parser;
use crate::Commands;

//cli em si
#[derive(Parser)]
#[command(name = "todo-cli")]
#[command(about = "Uma CLI simples de lista de tarefas escrita em Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command:Commands,
}


//tabela
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct TodoItem {
    pub(crate) id: usize,
    pub(crate) content: String,
    pub(crate) completed: bool,
}
