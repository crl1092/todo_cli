use clap::Parser;
use colored::Colorize;
use crate::enums_items::enums_items::Commands;
use crate::functions_auxiliary::functions_auxiliary::{load_todos, save_todos};
use crate::struct_items::struct_items::{Cli, TodoItem};

pub fn implementation() {
    let cli = Cli::parse();
    let mut  todos = load_todos();
    match &cli.command {
        Commands::Add { task } => {
            let id = todos.len() + 1;
            let new_todo = TodoItem {
                id,
                content: task.to_string(),
                completed: false,
            };
            todos.push(new_todo);
            save_todos(&todos);
            // Mensagem estilizada em verde e negrito
            println!("{}", "🚀 Tarefa adicionada com sucesso!".green().bold());
        }
        Commands::List => {
            if todos.is_empty() {
                // Mensagem em azul quando não há tarefas
                println!("{}", "🎉 Nenhuma tarefa encontrada! Sua lista está limpa.".cyan());
                return;
            }
            // Cabeçalho em negrito e sublinhado
            println!("\n{}", "📋 SUA LISTA DE TAREFAS:".bold().underline());
            for item in &todos {
                if item.completed {
                    // Tarefas concluídas: Status verde [X] e texto em cinza escuro (dimmed)
                    let status = "[X]".green().bold();
                    println!("  {} {}: {}", status, item.id.to_string().dimmed(), item.content.dimmed());
                } else {
                    // Tarefas pendentes: Status amarelo [ ] e ID/texto em branco destacado
                    let status = "[ ]".yellow().bold();
                    println!("  {} {}: {}", status, item.id, item.content.normal());
                }
            }
            println!();
        }
        Commands::Done { id } => {
            if let Some(item) = todos.iter_mut().find(|t| t.id == *id) {
                item.completed = true;
                save_todos(&todos);
                // Feedback de conclusão em verde-claro
                println!("{}", format!("✅ Tarefa {} marcada como concluída!", id).green());
            } else {
                // Erros destacados em vermelho
                println!("{}", format!("❌ Erro: Tarefa com o ID {} não foi encontrada.", id).red().bold());
            }
        }
        Commands::Delete { id } => {
            let tamanho_antes = todos.len();
            todos.retain(|item| item.id != *id);

            if todos.len() < tamanho_antes {
                for (index, item) in todos.iter_mut().enumerate() {
                    item.id = index + 1;
                }
                save_todos(&todos);
                // Feedback de deleção em magenta (roxo)
                println!("{}", format!("🗑️ Tarefa {} removida e IDs reorganizados!", id).magenta());
            } else {
                println!("{}", format!("❌ Erro: Tarefa com o ID {} não foi encontrada.", id).red().bold());
            }
        }
        Commands::DeleteAll => {
            if !todos.is_empty() {
                todos.clear();
                println!("{}","🗑️ Todas as Tarefas Expluidas com sucesso!".green().bold());
            } else {
                println!("{}", "❌ Erro: Não foi possivel limpar todas as tarefas, pois não há nenhuma tarefa para limpar.".red().bold());
            }
        }
    }
}