⚠️ Portfolio project - NOT for use in production ⚠️ A full-stack banking ledger with machine learning aspects.

# Prerequisites

Required tools:
- pnpm
- cargo
- docker

# Setup

Clone the repository:
```sh
git clone https://github.com/reiss-d/portfolio-banking.git
cd portfolio-banking
```

Initialise the project:
```sh
pnpm install
# Run the setup script
pnpm setup
# Install sqlx-cli to manage database migrations
cargo install sqlx-cli --version 0.9.0 --no-default-features --features rustls,postgres,sqlx-toml
# Start the database
pnpm db:up
# Run the database migrations
pnpm db:migrate
```
