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

## Embedding Model Setup

This project requires a text embedding service for generating vector embeddings. We recommend using [Text Embeddings Inference](https://github.com/huggingface/text-embeddings-inference) with the [Qwen3-Embedding-0.6B](https://huggingface.co/Qwen/Qwen3-Embedding-0.6B) model.

### Install Text Embeddings Inference

Follow the installation instructions from the [TEI repository](https://github.com/huggingface/text-embeddings-inference). The recommended approach is to use Docker:

```bash
model=Qwen/Qwen3-Embedding-0.6B
volume=$PWD/data # share a volume with the Docker container to avoid downloading weights every run

docker run --gpus all -p 8080:80 -v $volume:/data --pull always ghcr.io/huggingface/text-embeddings-inference:latest --model-id $model
```

For CPU-only installations, you can install TEI locally:

```bash
# Install Rust first if not already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install text-embeddings-inference with ONNX backend (recommended for x86)
cargo install --path router -F ort
```

### Run the Embedding Server

Start the embedding server with the Qwen3-Embedding-0.6B model:

```bash
text-embeddings-router --model-id "Qwen/Qwen3-Embedding-0.6B" --port 8080 --auto-truncate --max-batch-tokens 10240
```

**Model Details:**
- **Model**: Qwen/Qwen3-Embedding-0.6B
- **Embedding Dimension**: 1024
- **Context Length**: 32k tokens

The server will run on `http://127.0.0.1:8080` by default.

### Configure the Backend

Edit `backend/conf.toml` and update the `[embedding_model_config]` section to point to your embedding server:

```toml
[embedding_model_config]
api_url = "127.0.0.1:8080"
```

Ensure the `api_url` matches the host and port where your embedding server is running.

### Initialize the database (direct shell commands)

Run these commands as a user with permission to manage Postgres:

```bash
# switch to the postgres superuser if needed
psql -d postgres <<'SQL'
CREATE USER ggg WITH PASSWORD 'pass';
CREATE DATABASE ggg_db WITH OWNER = ggg;
\c ggg_db
CREATE EXTENSION IF NOT EXISTS vector;
SQL
```

Init test db:
```bash
 psql-18 -d postgres <<'SQL'
CREATE USER ggg WITH PASSWORD 'pass';
CREATE DATABASE test_db WITH OWNER = ggg;
\c test_db
CREATE EXTENSION IF NOT EXISTS vector;
SQL
```

### Build and run the backend

From the `backend` directory:

```bash
cargo build
cargo run
```

Adjust any environment variables or [configuration files](./backend/conf.toml) as needed for your setup.
