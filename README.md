
# Vaultd - Project-Scoped Secret Manager

Vaultd is a **lightweight CLI tool written in Rust** for managing secrets at the **project level**, without relying on global environment variables or insecure `.env` files.

It enforces **strict isolation**, ensuring secrets belong only to the project they are created in.


## Problem
Most developers today rely on:

- `.env` files → ❌ plain text, easy to leak  
- Global environment variables → ❌ shared across projects  

This leads to:
- accidental exposure  
- poor secret management  
- hard-to-debug environments  


## ✅ Solution
Vaultd introduces a simple approach:

- 📁 **Project-scoped secrets**
- 🔒 **No global leakage**
- ⚙️ **Explicit CLI workflow**

Each project maintains its own isolated vault: .vaultd/


## ✨ Features

#### Core Commands

```bash
vaultd init              # Initialize vault in current project
vaultd set KEY=VALUE     # Store a secret
vaultd get KEY           # Retrieve a secret
```


## Project Isolation
- Secrets are stored only inside .vaultd/
- Commands fail if the project is not initialized
- No accidental cross-project leaks


## Minimal & Predictable
- No background services
- No external dependencies
- Simple and transparent behavior


## 📦 Installation
#### Build from source
```bash
git clone https://github.com/your-username/vaultd
cd vaultd
cargo build --release
```

Binary will be available at:
```bash
target/release/vaultd
```

Global Install (Manual)
``` bash 
cp target/release/vaultd /usr/local/bin/
```

Now you can run:
``` bash
vaultd --help
```

## ⚙️ Usage
Initialize a project
``` bash
vaultd init
```
Creates:
``` bash
.vaultd/
```
Store a secret
``` bash
vaultd set DB_URL=postgres://localhost
```

Retrieve a secret
``` bash
vaultd get DB_URL
```

📁 Project Structure
``` bash
.vaultd/
└── secrets.json
```

⚠️ Currently stored in plain text (encryption planned)



## 🔐 Security Notice

Vaultd is not fully secure yet.

Current limitations:
- Secrets are stored in plain text
- No encryption layer yet

Planned:
- AES encryption
- Secure key handling
- Runtime secret injection (vaultd run)


## 📄 License

MIT License

## ⚡ Final Note

Vaultd is designed for developers who want a simple, local, and controlled secret management workflow.

It’s not trying to replace enterprise tools — just fix everyday problems cleanly.
