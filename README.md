Ging gang goolie

## Backend installation

### Requirements

- **PostgreSQL**: `postgresql@18` (or compatible 18.x)
- **pgvector extension**: `vector` extension for Postgres (see below)
- **Rust toolchain**: `cargo` and `rustc` (stable)

### Install dependencies (macOS)

On macOS with Homebrew:

```bash
brew install postgresql@18
brew install pgvector
brew install rustup
rustup-init -y
```

After that, ensure `cargo` is on your `PATH` (usually by restarting your shell or sourcing your profile).

### Install dependencies (Linux)

On Debian/Ubuntu (example):

```bash
sudo apt update
sudo apt install -y postgresql-18 postgresql-server-dev-18 build-essential curl

# install pgvector for Postgres 18 (package name may vary by distro)
sudo apt install -y postgresql-18-pgvector

# install Rust (cargo)
curl https://sh.rustup.rs -sSf | sh -s -- -y
```

Please **read the pgvector installation guide** for your OS and Postgres version:
`https://github.com/pgvector/pgvector/blob/master/README.md`

### Initialize the database (direct shell commands)

Run these commands as a user with permission to manage Postgres:

```bash
# switch to the postgres superuser (if needed)
psql -d postgre <<'SQL'
CREATE USER ggg WITH PASSWORD 'pass';
CREATE DATABASE ggg_db WITH OWNER = ggg;
\c ggg_db
CREATE EXTENSION IF NOT EXISTS vector;
SQL
```

### Build and run the backend

From the `backend` directory:

```bash
cargo build
cargo run
```

Adjust any environment variables or configuration files as needed for your setup.
