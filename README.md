# MasterEnv

Cross-platform environment variable manager for multi-repo projects.

MasterEnv scans your project's repositories, collects all configuration variables into a central `.masterenv` file, detects conflicts and port collisions, and provides a GUI to resolve them.

---

## Installation

### Prerequisites

- **Rust & Cargo**: Install via [rustup.rs](https://rustup.rs)

### Build from source

```bash
git clone https://github.com/QVL-CustHome/masterenv.git
cd masterenv
cargo build --release
```

The binary will be at `./target/release/masterenv` (or `masterenv.exe` on Windows).

### Quick setup

Clone or copy the `MasterEnv` repository inside your multi-repo project:

```
my-project/
├── .masterenv           # Created automatically by MasterEnv
├── MasterEnv/           # Drop this repo here
│   ├── src/
│   ├── Cargo.toml
│   ├── app-config.toml  # MasterEnv configuration
│   └── target/release/masterenv.exe
├── api-admin/
│   └── .env
├── front-admin/
│   └── .env
└── api-client/
    ├── .env
    └── config.toml
```

MasterEnv automatically scans the parent directory (the project root) and ignores its own folder.

---

## Usage

### Basic sync (headless)

From the MasterEnv directory:

```bash
cd my-project/MasterEnv
cargo run --release
# or
./target/release/masterenv
```

Scans all sibling repositories (parent directory), builds/updates `.masterenv` at the project root, and synchronizes variables. If no conflicts or port issues are found, runs silently.

If conflicts or occupied ports are detected, the GUI opens automatically for resolution.

### Open the editor GUI

```bash
./target/release/masterenv --edit
```

Opens the full graphical editor regardless of conflicts. Browse variables by repo, edit values, and check port status.

### Check ports only

```bash
./target/release/masterenv --check
```

Prints a report of all port variables and their status (free/occupied) to stdout. No GUI, no file changes.

### Custom project path

```bash
./target/release/masterenv --path /home/user/my-project
```

Run MasterEnv on a different project root directory.

---

## Configuration

### `app-config.toml`

```toml
# File extensions to scan for variables
config_files = [".env", ".toml", ".ini", ".conf", ".cfg", ".properties", ".yaml", ".yml"]

# Directories to skip during scanning
ignored_directories = ["target", ".git", "node_modules", ".idea", ".vscode", "dist", "build", "__pycache__"]
```

- **config_files**: List of file extensions MasterEnv will parse for `KEY=VALUE` pairs.
- **ignored_directories**: Directories excluded from recursive scanning.

---

## `.masterenv` file format

The `.masterenv` file is the central source of truth. Variables are grouped by repository, separated by `#######` headers:

```properties
####### api-admin #######
ADMIN_PORT=3000
ADMIN_DB_HOST=localhost
ADMIN_DB_PORT=5432

####### front-admin #######
FRONT_PORT=3001
ADMIN_API_URL=http://localhost:3000

####### api-client #######
CLIENT_PORT=4000
CLIENT_DB_PORT=5433
```

### Rules

- Each repo has its own section with a `####### repo-name #######` header.
- A variable cannot appear in two sections. If the same key exists in multiple repos with different values, MasterEnv detects it as a **conflict**.
- Conflicts are resolved either through the GUI or by manually editing `.masterenv`.

---

## Conflict resolution

When the same variable name exists in multiple repos with different values, MasterEnv collects all conflicts and presents them in a single resolution screen.

### How it works

1. MasterEnv scans all repos and extracts variables.
2. If `ADMIN_PORT` exists in `api-admin` (value `3000`) and `front-admin` (value `3001`), a conflict is detected.
3. The GUI opens with all conflicts listed.
4. For each conflict, choose which repo's value to keep, or enter a custom value.
5. Click **Save & Sync** to apply all resolutions at once.

### Ownership rule

The variable belongs to the repo that "creates" it. If `api-admin` defines `ADMIN_PORT`, that's the authoritative source. Other repos using `ADMIN_PORT` should receive the value from `api-admin`.

---

## Port management

MasterEnv automatically detects variables that contain port numbers (any variable with `port` in its name, case-insensitive).

### What it checks

- **Specific ports**: For each port variable, MasterEnv tries to bind to `127.0.0.1:<port>` to verify availability.
- **System ports**: Lists all currently occupied ports on the system using OS-native tools (`netstat` on Windows, `ss` on Linux, `lsof` on macOS).

### Port conflict resolution

If a port is occupied:

1. The GUI highlights the port in red.
2. A field lets you enter a new port number.
3. MasterEnv validates in real time that the new port is not already taken.
4. You cannot save an occupied port.

---

## GUI overview

### Toolbar (top)

- **Rescan**: Re-scans all repos and refreshes the variable list.
- **Refresh Ports**: Re-checks which ports are occupied.
- **Save & Sync**: Saves `.masterenv` and propagates values to all repo config files. Disabled until all conflicts are resolved.

### Sidebar (left)

- Lists all detected repos with their variable count.
- Shows conflict and port issue counts per repo.
- Click a repo to filter the editor to that repo only.
- **All repos**: Shows variables from all repos.
- **Show conflicts**: Toggle the conflict resolution panel.

### Editor (center)

- Displays variables in a table: **Variable** | **Value** | **Status**.
- Values are editable inline.
- Port variables show real-time status (free/occupied).

### Port Status (center, collapsible)

- Summary table of all port variables with their status.
- Lists all system-occupied ports.

### Conflict Resolution (bottom)

- Appears when conflicts or port issues exist.
- For variable conflicts: radio buttons to choose which repo's value wins, or enter a custom value.
- For port conflicts: input field for a new port, with real-time validation.
- Progress indicator: "X / Y issues resolved".

---

## Synchronization

When you save, MasterEnv:

1. Writes the `.masterenv` file with all resolved values.
2. Scans each repo's config files.
3. For each `KEY=VALUE` line where `KEY` exists in `.masterenv`, replaces the value with the master value.
4. Preserves file formatting (TOML spacing/quotes, .env format).
5. Only writes files that actually changed.

MasterEnv works by **synchronization**, not injection. It will not create a variable in a config file if the key does not already exist there.

---

## Cross-platform support

| OS | Port scanning method | GUI |
|----|---------------------|-----|
| Windows | `netstat -ano -p TCP` + `TcpListener::bind` | Native (OpenGL/WGPU) |
| Linux | `ss -tlnp` + `TcpListener::bind` | Native (OpenGL/WGPU) |
| macOS | `lsof -iTCP -sTCP:LISTEN` + `TcpListener::bind` | Native (OpenGL/WGPU) |

---

## Author

Developed by Martin QUEVAL
