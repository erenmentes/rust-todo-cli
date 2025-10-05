## 📝 Rust CLI To-do Manager

A simple command-line To-do manager. It stores your tasks in `todos.json` and supports adding, listing, completing, and deleting tasks.

### 🧰 Requirements
- Rust and Cargo (`https://www.rust-lang.org/`)

### 🛠️ Install and Build
```bash
# clone the repo (example)
git clone <repo-url> zzz && cd zzz

# debug build
cargo build

# or optimized build
cargo build --release
```

### 🏃 Run
Development (debug) binary:
```bash
cargo run -- <command> [options]
```

With built binary (Windows example):
```bash
./target/debug/zzz.exe <command> [options]
# or
./target/release/zzz.exe <command> [options]
```

### 🚀 Usage
Commands and main flags:

- ➕ `add` — add a new task
  - `-t, --title <text>`: Task title (required)

- 📋 `list` — list all tasks

- ✅ `done` — mark a task as done
  - `-i, --id <number>`: Task id (required)

- 🗑️ `delete` — delete a task
  - `-i, --id <number>`: Task id (required)

🔧 Examples:
```bash
# Add task
cargo run -- add -t "Buy groceries"

# List
cargo run -- list

# Mark task done (ID: 1)
cargo run -- done -i 1

# Delete task (ID: 1)
cargo run -- delete -i 1
```

🪟 Using the Windows binary directly:
```powershell
./target/debug/zzz.exe add -t "Read a book"
./target/debug/zzz.exe list
./target/debug/zzz.exe done -i 2
./target/debug/zzz.exe delete -i 2
```

### 💾 Data File
- Uses `todos.json` in the working directory.
- If it doesn't exist, it will be created automatically.

### ℹ️ Notes
- Built with `clap`; configuration and help texts included (`-h/--help`).
- Uses `serde` and `serde_json` for JSON serialization.
