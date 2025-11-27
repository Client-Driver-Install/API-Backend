# Guide de développement

Guide complet pour développer le backend Driver Installer sur Ubuntu avec cross-compilation Windows.

## Table des matières

- [Setup initial](#setup-initial)
- [Workflow quotidien](#workflow-quotidien)
- [Commandes Make](#commandes-make)
- [Stratégie de tests](#stratégie-de-tests)
- [Debugging](#debugging)
- [FAQ](#faq)

## Setup initial

### 1. Cloner le projet

```bash
git clone <repo-url>
cd API-Backend
```

### 2. Vérifier les prérequis

```bash
# Rust et toolchain (configuré automatiquement via rust-toolchain.toml)
rustup show

# MinGW pour cross-compilation Windows
x86_64-w64-mingw32-gcc --version

# Si MinGW n'est pas installé
sudo apt install -y mingw-w64
```

### 3. Installer les hooks Git

```bash
./scripts/setup-hooks.sh
```

Cela configure automatiquement :
- Pre-commit : Formatage, linting, tests unitaires
- Pre-push : Validation complète + build Windows

### 4. Première compilation

```bash
# Build Linux
cargo build --release

# Build Windows (cross-compilation)
cargo build --release --target x86_64-pc-windows-gnu

# Ou utiliser Make
make build
make build-windows
```

## Workflow quotidien

### Cycle de développement recommandé

```bash
# 1. Créer une branche de feature
git checkout -b feature/nom-feature

# 2. Développer avec feedback rapide
cargo check                    # Vérification syntaxe (très rapide)
cargo test --lib               # Tests unitaires (rapide)
cargo clippy                   # Linting

# 3. Avant de commit
make check-all                 # Validation complète

# 4. Commit (le hook pre-commit s'exécute automatiquement)
git add .
git commit -m "feat: description"

# 5. Push (le hook pre-push s'exécute automatiquement)
git push origin feature/nom-feature
```

### Développement itératif

Pour un feedback immédiat pendant le développement :

```bash
# Option 1: cargo-watch (recommandé)
cargo install cargo-watch
make watch

# Option 2: check manuel rapide
cargo check --all
```

## Commandes Make

### Commandes principales

| Commande | Description | Temps d'exécution |
|----------|-------------|-------------------|
| `make fmt` | Formater le code | < 5s |
| `make lint` | Linting strict avec clippy | 10-30s |
| `make test` | Tous les tests | 20-60s |
| `make test-unit` | Tests unitaires uniquement | 5-15s |
| `make build` | Build Linux | 30-90s |
| `make build-windows` | Build Windows | 30-90s |
| `make check-all` | **Validation complète avant commit** | 60-120s |
| `make ci-local` | Simulation CI/CD | 60-120s |
| `make clean` | Nettoyer les artefacts | < 5s |
| `make help` | Afficher l'aide | < 1s |

### Workflow recommandé par fréquence

**Pendant le développement** (fréquent) :
```bash
cargo check              # Très rapide
cargo test --lib         # Tests unitaires
```

**Avant commit** (toujours) :
```bash
make check-all          # Obligatoire
```

**Avant push** (si pas de hooks) :
```bash
make ci-local           # Simulation complète
```

## Stratégie de tests

### Tests unitaires (Linux uniquement)

Tests rapides exécutés sur chaque commit :

```bash
# Tous les tests unitaires
make test-unit

# Par package
cargo test --package engine-core --lib
cargo test --package engine-core --test engine
cargo test --package engine-core --test security
cargo test --package engine-core --test integration
```

**Caractéristiques** :
- Utilisent `StubApi` pour simuler Windows
- Rapides (< 15s)
- Pas de dépendances Windows
- Couvrent la logique métier

### Tests d'intégration (Windows)

Tests complets nécessitant Windows :

```bash
# Sur machine Windows ou VM
cargo test --all

# Tests spécifiques Windows
cargo test --package platform-win
```

**Caractéristiques** :
- Utilisent les vraies APIs Windows
- Plus lents
- Nécessitent Windows 10/11
- Validations finales

### Couverture de tests

```bash
# Installer tarpaulin (une seule fois)
cargo install cargo-tarpaulin

# Générer rapport de couverture
cargo tarpaulin --out Html --output-dir coverage
```

## Debugging

### Sur Ubuntu (développement)

#### Debugging avec StubApi

```bash
# Logs détaillés
RUST_LOG=debug cargo run --bin driver-cli -- scan

# Logs très verbeux
RUST_LOG=trace cargo run --bin driver-cli -- scan

# Debugging avec lldb/gdb
rust-gdb target/debug/driver-cli
```

#### Vérifier la compilation Windows

```bash
# Build en mode debug pour Windows
cargo build --target x86_64-pc-windows-gnu

# Vérifier les symboles
file target/x86_64-pc-windows-gnu/debug/driver-cli.exe
```

### Sur Windows (validation finale)

#### Test du binaire compilé

```bash
# Copier le binaire depuis Ubuntu vers Windows
# Sur Ubuntu:
scp target/x86_64-pc-windows-gnu/release/driver-cli.exe user@windows-vm:~/

# Sur Windows:
.\driver-cli.exe scan
```

#### Debugging Windows

```bash
# Avec droits administrateur
Set-ExecutionPolicy Bypass -Scope Process
$env:RUST_LOG="debug"
.\driver-cli.exe scan
```

### Problèmes courants

#### Erreur de linker MinGW

```bash
# Vérifier la configuration
cat .cargo/config.toml

# Vérifier MinGW
which x86_64-w64-mingw32-gcc
```

#### Tests qui échouent

```bash
# Nettoyer et rebuilder
make clean
cargo build --all

# Tests individuels pour isoler le problème
cargo test --package engine-core --test engine -- --nocapture
```

#### Problèmes de cache

```bash
# Nettoyer le cache Cargo
cargo clean
rm -rf ~/.cargo/registry/cache

# Rebuilder
cargo build
```

## Architecture du code

### Structure modulaire

```
engine-core/          # Logique portable
├── src/
│   ├── platform.rs   # Interface SystemApi
│   ├── stub.rs       # Implémentation stub (Linux)
│   ├── security.rs   # Validation des entrées
│   └── lib.rs        # Engine principal
└── tests/            # Tests unitaires

platform-win/         # Implémentation Windows
├── src/
│   └── lib.rs        # WinApi avec SetupAPI
└── tests/
    └── windows_only.rs

cli/                  # Interface utilisateur
└── src/
    └── main.rs       # Point d'entrée
```

### Ajout de fonctionnalités

Pour ajouter une nouvelle fonctionnalité :

1. **Définir l'interface** dans `engine-core/src/platform.rs`
2. **Implémenter le stub** dans `engine-core/src/stub.rs` (pour tests)
3. **Implémenter Windows** dans `platform-win/src/lib.rs`
4. **Ajouter des tests** dans `engine-core/tests/`
5. **Exposer dans CLI** si nécessaire dans `cli/src/main.rs`

Voir [CONTRIBUTING.md](CONTRIBUTING.md) pour des exemples détaillés.

## CI/CD

### GitHub Actions

Le projet utilise 3 jobs CI/CD :

1. **test-linux** : Tests unitaires rapides (sur chaque commit)
2. **build-windows** : Compilation Windows + artefacts
3. **test-windows** : Tests d'intégration (branches main/develop uniquement)

### Artifacts

Les binaires Windows sont disponibles dans les artifacts GitHub Actions :
- Nom : `driver-cli-windows`
- Contient : `driver-cli.exe`
- Rétention : 7 jours

### Simulation locale du CI

```bash
# Simulation complète
make ci-local

# Par étapes
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all --lib
cargo build --release --target x86_64-pc-windows-gnu
```

## Optimisation des performances

### Compilation plus rapide

```bash
# Utiliser mold linker (Linux)
sudo apt install mold
export RUSTFLAGS="-C link-arg=-fuse-ld=mold"

# Utiliser sccache pour cache partagé
cargo install sccache
export RUSTC_WRAPPER=sccache
```

### Build incrémental

```bash
# Activé par défaut en mode dev
# Pour release (plus lent mais plus petit)
cargo build --release
```

## FAQ

### Q: Puis-je développer 100% sur Ubuntu ?

**R:** Oui ! Le `StubApi` permet de développer et tester toute la logique métier sur Ubuntu. Seule la validation finale nécessite Windows.

### Q: Comment tester sur Windows sans VM ?

**R:** Utilisez GitHub Actions - les tests Windows s'exécutent automatiquement sur les branches main/develop.

### Q: Les hooks Git sont-ils obligatoires ?

**R:** Recommandés mais pas obligatoires. Ils garantissent la qualité avant commit. Sinon, lancez `make check-all` manuellement.

### Q: Combien de temps prend la compilation Windows ?

**R:** Première compilation : 2-3 minutes. Compilations incrémentales : 30-60 secondes.

### Q: Puis-je utiliser Wine pour tester ?

**R:** Partiellement. Wine peut exécuter le binaire mais ne peut pas appeler `pnputil` ni les APIs SetupAPI.

### Q: Comment débugger les erreurs de cross-compilation ?

**R:** 
```bash
# Vérifier la configuration
rustup show
cargo --version
x86_64-w64-mingw32-gcc --version

# Vérifier .cargo/config.toml
cat .cargo/config.toml

# Build verbeux
cargo build --target x86_64-pc-windows-gnu -vv
```

### Q: Que faire si les tests sont lents ?

**R:**
```bash
# Lancer uniquement les tests unitaires
make test-unit

# Paralléliser avec --test-threads
cargo test -- --test-threads=8

# Utiliser cargo-nextest (plus rapide)
cargo install cargo-nextest
cargo nextest run
```

## Ressources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/master/)
- [Windows crate docs](https://docs.rs/windows/latest/windows/)
- [Cross-compilation guide](https://rust-lang.github.io/rustup/cross-compilation.html)

## Support

- **Issues** : Rapporter les bugs
- **Discussions** : Questions générales
- **Pull Requests** : Contributions bienvenues !

