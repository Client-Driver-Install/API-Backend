# Requirements

## Système

### Ubuntu/Linux (Développement)
- **OS** : Ubuntu 20.04+ ou distribution Linux équivalente
- **Build tools** : `build-essential`, `pkg-config`
- **Git** : Pour le contrôle de version
- **Make** : Pour les commandes de développement

### Windows (Production)
- **OS** : Windows 10/11 ou Windows Server 2019+
- **PowerShell** : Pour l'exécution des scripts
- **Accès administrateur** : Pour l'installation de drivers

## Rust

### Version requise
- **Rust** : 1.77+ (stable)
- **Cargo** : Inclus avec Rust
- **Composants** : `rustfmt`, `clippy`

### Installation automatique
Le fichier `rust-toolchain.toml` configure automatiquement :
- Toolchain stable
- Composants rustfmt et clippy
- Cibles Linux et Windows

### Installation manuelle
```bash
# Installation Rust
curl https://sh.rustup.rs -sSf | sh -s -- -y
source "$HOME/.cargo/env"

# Composants requis
rustup component add rustfmt clippy

# Cibles cross-compilation
rustup target add x86_64-pc-windows-gnu
```

## Dépendances système

### Ubuntu/Linux
```bash
sudo apt update
sudo apt install -y build-essential pkg-config curl git make
```

### Windows
- **Visual Studio Build Tools** (optionnel, pour compilation native)
- **Windows SDK** (inclus avec Windows 10/11)

## Outils de développement

### Recommandés
- **VS Code** avec extension Rust
- **Git** pour le contrôle de version
- **Make** pour les commandes de build

### Optionnels
- **Docker** : Pour l'environnement de développement isolé
- **mingw-w64** : Pour la cross-compilation Windows (Linux)

## Vérification

### Test de l'installation
```bash
# Vérifier Rust
rustc --version
cargo --version

# Vérifier les composants
rustup component list --installed

# Test de compilation
cargo build
cargo test
```

### Test des outils
```bash
# Formatage
make fmt

# Linting
make lint

# Tests
make test
```

## Environnement de développement

### Variables d'environnement
```bash
# Logging (optionnel)
export RUST_LOG=info

# Cible de compilation (optionnel)
export CARGO_BUILD_TARGET=x86_64-unknown-linux-gnu
```

### Configuration Git
```bash
# Hooks pre-commit (automatique)
git config core.hooksPath .githooks
```

## Dépannage

### Problèmes courants

**Erreur de linker Windows :**
```bash
# Solution : Utiliser GitHub Actions pour la compilation Windows
# Ou installer mingw-w64 sur Linux
```

**Composants Rust manquants :**
```bash
rustup component add rustfmt clippy
```

**Permissions insuffisantes :**
```bash
# Sur Linux, éviter sudo avec cargo
# Utiliser rustup pour l'installation système
```
