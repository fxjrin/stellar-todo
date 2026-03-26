#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec};

// Struktur data untuk Todo item
#[contracttype]
#[derive(Clone, Debug)]
pub struct Todo {
    pub id: u64,
    pub owner: Address,
    pub title: String,
    pub description: String,
    pub completed: bool,
}

// Storage key untuk data todos
const TODO_DATA: Symbol = symbol_short!("TODO_DATA");

#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {
    // Fungsi untuk membuat todo baru
    pub fn create_todo(env: Env, owner: Address, title: String, description: String) -> String {
        // Verify owner authorization
        owner.require_auth();

        // Ambil data todos dari storage
        let mut todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));

        // Buat todo baru
        let todo = Todo {
            id: env.prng().gen::<u64>(),
            owner: owner,
            title: title,
            description: description,
            completed: false,
        };

        // Tambahkan todo baru
        todos.push_back(todo);

        // Simpan ke storage
        env.storage().instance().set(&TODO_DATA, &todos);

        return String::from_str(&env, "Todo berhasil dibuat");
    }

    // Fungsi untuk mendapatkan todos milik user tertentu
    pub fn get_user_todos(env: Env, user: Address) -> Vec<Todo> {
        let todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));
        let mut user_todos: Vec<Todo> = Vec::new(&env);

        // Filter todos berdasarkan owner
        for i in 0..todos.len() {
            let todo = todos.get(i).unwrap();
            if todo.owner == user {
                user_todos.push_back(todo);
            }
        }

        return user_todos;
    }

    // Fungsi untuk toggle status complete todo
    pub fn toggle_todo(env: Env, user: Address, id: u64) -> String {
        // Verify user authorization
        user.require_auth();

        let mut todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));

        // Cari dan toggle todo
        for i in 0..todos.len() {
            let mut todo = todos.get(i).unwrap();
            if todo.id == id {
                // Verify ownership
                if todo.owner != user {
                    return String::from_str(&env, "Bukan todo milik kamu");
                }

                // Toggle completed status
                todo.completed = !todo.completed;
                todos.set(i, todo);

                env.storage().instance().set(&TODO_DATA, &todos);
                return String::from_str(&env, "Status todo berhasil diubah");
            }
        }

        return String::from_str(&env, "Todo tidak ditemukan");
    }

    // Fungsi untuk menghapus todo (hanya owner)
    pub fn delete_todo(env: Env, user: Address, id: u64) -> String {
        // Verify user authorization
        user.require_auth();

        let mut todos: Vec<Todo> = env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));

        // Cari dan hapus todo
        for i in 0..todos.len() {
            let todo = todos.get(i).unwrap();
            if todo.id == id {
                // Verify ownership
                if todo.owner != user {
                    return String::from_str(&env, "Bukan todo milik kamu");
                }

                todos.remove(i);
                env.storage().instance().set(&TODO_DATA, &todos);
                return String::from_str(&env, "Todo berhasil dihapus");
            }
        }

        return String::from_str(&env, "Todo tidak ditemukan");
    }

    // Fungsi untuk mendapatkan semua todos (optional)
    pub fn get_all_todos(env: Env) -> Vec<Todo> {
        return env.storage().instance().get(&TODO_DATA).unwrap_or(Vec::new(&env));
    }
}

mod test;