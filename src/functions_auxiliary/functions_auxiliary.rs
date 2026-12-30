use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::PathBuf;
use colored::Colorize;
use crate::struct_items::struct_items::TodoItem;

pub fn get_data_path() -> PathBuf {
    // Busca a pasta de dados do usuário (AppData no Win, ~/.local/share no Linux)
    let mut path = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));

    // Cria uma pasta própria para o seu app
    path.push("todo-list-cli");

    // Garante que a pasta exista no sistema
    if !path.exists() {
        fs::create_dir_all(&path).expect("Não foi possível criar a pasta do aplicativo");
    }

    // Define o nome do arquivo final
    path.push("todos.dat");
    path
}


//pegar tudo
 pub fn load_todos() -> Vec<TodoItem> {
    let path = get_data_path();

    if !path.exists() {
        return Vec::new();
    }

    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return Vec::new(),
    };

    let mut buffer = Vec::new();
    if file.read_to_end(&mut buffer).is_err() {
        return Vec::new();
    }

    // Tenta decodificar usando o Postcard seguro
    postcard::from_bytes(&buffer).unwrap_or_else(|_| {
        // Detecção de adulteração manual ou arquivo corrompido
        println!("{}", "\n⚠️ ALERTA DE SEGURANÇA: O arquivo de dados foi modificado externamente ou corrompido!".red().bold());
        println!("{}", "Criando uma nova lista limpa para segurança do aplicativo.\n".yellow());
        Vec::new()
    })
}

pub fn save_todos(todos: &[TodoItem]) {
    let path = get_data_path();

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
        .expect("Não foi possível abrir o arquivo para salvar.");

    // Serializa as tarefas em um vetor de bytes compacto (formato binário seguro e atualizado)
    let bytes = postcard::to_allocvec(todos)
        .expect("Erro grave ao codificar os dados em formato protegido.");

    file.write_all(&bytes)
        .expect("Erro ao gravar os dados protegidos no disco.");
}