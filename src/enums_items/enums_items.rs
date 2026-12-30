use clap::Subcommand;


//commandos da cli
#[derive(Subcommand)]
pub enum Commands {
    #[command(about = "Adiciona uma tarefa")]
    Add {
        task: String,
    },
    #[command(about = "Lista todas as tarefas")]
    List,
    #[command(about = "Marca uma tarefa como concluida")]
    Done {
        id: usize,
    },
    #[command(about = "Deleta uma tarefa")]
    Delete {
        id: usize
    },
    #[command(about = "limpa todas as tarefas")]
    DeleteAll
}