# Forge

A production-grade CLI tool for scaffolding opinionated project templates with Docker, linting, testing, and CI/CD pre-configured.

## Installation

### From Source

```bash
cargo install --path .
```

### Pre-built Binaries

Download the latest release from the [releases page](https://github.com/forge-cli/forge/releases).

## Quick Start

```bash
# Create a new project
forge new my-api --template node-express

# List available templates
forge list

# Navigate to your project
cd my-api

# Install dependencies
npm install

# Start development server
npm run dev
```

## Command Reference

| Command | Description |
|---------|-------------|
| `forge new <name> --template <template>` | Scaffold a new project |
| `forge list` | List available templates |
| `forge lint` | Run linter for current project |
| `forge test` | Run test suite |
| `forge docker build` | Build Docker image |
| `forge docker up` | Start Docker Compose stack |
| `forge docs` | Regenerate README.md |
| `forge --version` | Print version |
| `forge --help` | Print help |

## Available Templates

| Template | Description |
|----------|-------------|
| `node-express` | Node.js + Express + TypeScript |
| `react-vite` | React + Vite + TypeScript |
| `rust-lib` | Rust library crate |
| `fullstack` | React frontend + Express backend (monorepo) |

## Template Comparison

| Feature | node-express | react-vite | rust-lib | fullstack |
|---------|--------------|------------|----------|-----------|
| Docker | ✓ | ✓ | - | ✓ |
| Linting | ESLint + Prettier | ESLint + Prettier | clippy + rustfmt | ESLint |
| Testing | Jest | Jest | Cargo test | Jest |
| CI/CD | GitHub Actions | GitHub Actions | GitHub Actions | GitHub Actions |
| TypeScript | ✓ | ✓ | - | ✓ |

## Example Usage

### Create a Node.js API

```bash
forge new my-api --template node-express
cd my-api
npm install
npm run dev
```

### Create a React App

```bash
forge new my-app --template react-vite
cd my-app
npm install
npm run dev
```

### Create a Rust Library

```bash
forge new my-lib --template rust-lib
cd my-lib
cargo build
cargo test
```

### Create a Fullstack App

```bash
forge new my-fullstack --template fullstack
cd my-fullstack
npm install
npm run dev
```

## Docker Usage

```bash
# Build and start all services
forge docker up

# View logs
docker-compose logs -f

# Stop services
docker-compose down

# Build production image
forge docker build
```

## Testing

```bash
# Run all tests
forge test

# Run tests with coverage
npm test -- --coverage
```

## Linting

```bash
# Run linter
forge lint
```

## Documentation

```bash
# Regenerate README.md
forge docs
```

## Project Structure

Generated projects include:

```
<project-name>/
├── src/                    # Source code
├── tests/                  # Test files
├── Dockerfile              # Multi-stage Docker build
├── docker-compose.yml      # Docker Compose configuration
├── .github/workflows/      # CI/CD workflows
├── package.json            # Dependencies and scripts
├── tsconfig.json          # TypeScript configuration
├── jest.config.js         # Jest configuration
├── forge.toml             # Forge configuration
└── README.md              # Auto-generated documentation
```

## Configuration

Projects are configured via `forge.toml`:

```toml
project-name = "my-project"
template = "node-express"
```

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

MIT