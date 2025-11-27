# Driver Installer (Backend)

[![CI](https://github.com/YOUR_USERNAME/API-Backend/workflows/CI/badge.svg)](https://github.com/YOUR_USERNAME/API-Backend/actions)
[![Rust Version](https://img.shields.io/badge/rust-1.77%2B-blue.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Un backend Rust pour l'installation de drivers Windows avec une architecture modulaire et portable.

## 🏗️ Architecture

- **`engine-core`** : Logique portable avec interface SystemApi
- **`platform-win`** : Implémentation Windows (SetupAPI + pnputil)
- **`cli`** : Interface en ligne de commande

## 🚀 Installation

### Prérequis
- Rust 1.77+ avec toolchain stable
- Sur Windows : accès à pnputil et SetupAPI

### Compilation
```bash
# Clone du repository
git clone <repo-url>
cd API-Backend

# Compilation complète
cargo build --release

# Tests
cargo test --all
```

## 📖 Utilisation

### CLI (Interface en ligne de commande)

```bash
# Scanner les périphériques
cargo run -p driver-cli -- scan

# Installer un driver depuis un fichier INF
cargo run -p driver-cli -- install path/to/driver.inf

# Avec logs détaillés
RUST_LOG=info cargo run -p driver-cli -- scan
```

### Exemples de sortie

**Scan des périphériques :**
```json
[
  {
    "instance_id": "PCI\\VEN_8086&DEV_3E98",
    "description": "Intel UHD Graphics",
    "driver_version": "27.20.100.9999",
    "status": "OK",
    "hardware_ids": ["PCI\\VEN_8086&DEV_3E98"]
  }
]
```

**Installation d'un driver :**
```bash
$ cargo run -p driver-cli -- install driver.inf
(stub) would run: pnputil /add-driver /path/to/driver.inf /install
```

## 🛠️ Développement

### Setup rapide

```bash
# Installation des hooks Git
./scripts/setup-hooks.sh

# Vérification complète
make check-all
```

### Commandes principales

```bash
# Formatage du code
make fmt

# Linting strict
make lint

# Tests unitaires (rapide)
make test-unit

# Tests complets
make test

# Build Linux
make build

# Build Windows (cross-compilation)
make build-windows

# Validation complète avant commit
make check-all
```

### Workflow de développement

Consultez le [Guide de développement](DEVELOPMENT.md) pour :
- Workflow quotidien détaillé
- Stratégie de tests (unitaires vs intégration)
- Debugging sur Ubuntu et Windows
- FAQ et résolution de problèmes

### Structure des tests
- **`engine-core/tests/`** : Tests unitaires de la logique métier
- **`platform-win/tests/`** : Tests d'intégration Windows (Windows uniquement)
- **Pre-commit hooks** : Formatage, linting et tests automatiques

## 🔒 Sécurité

Le module `security` valide les chemins INF pour :
- ✅ Vérification de l'existence du fichier
- ✅ Validation de l'extension `.inf` (insensible à la casse)
- ✅ Canonicalisation des chemins (protection contre les liens symboliques)
- ✅ Protection contre les chemins malveillants

## 🌐 CI/CD

### GitHub Actions

Le projet utilise GitHub Actions pour une validation automatique :

**Sur chaque commit** :
- ✅ Tests unitaires Linux avec StubApi
- ✅ Formatage et linting strict
- ✅ Compilation Windows (cross-compilation)

**Sur branches main/develop** :
- ✅ Tests d'intégration Windows complets
- ✅ Génération d'artefacts Windows

### Artifacts générés
- `driver-cli-windows` : Binaire Windows prêt à l'emploi (rétention 7 jours)

### Développement local

Simulez le CI localement avant de push :

```bash
make ci-local
```

## 📦 Dépendances principales

- **`anyhow`** : Gestion d'erreurs
- **`tokio`** : Runtime async
- **`serde`** : Sérialisation JSON
- **`tracing`** : Logging structuré
- **`windows`** : API Windows (Windows uniquement)

## 🎯 Plateformes supportées

- **Ubuntu/Linux** : Mode développement avec StubApi
- **Windows** : Mode production avec WinApi (SetupAPI + pnputil)

## 📚 Documentation

- **[Guide de développement](DEVELOPMENT.md)** : Workflow complet, debugging, FAQ
- **[Guide de contribution](CONTRIBUTING.md)** : Standards de code, conventions
- **[Requirements](REQUIREMENTS.md)** : Spécifications détaillées du projet

## 🤝 Contribution

Les contributions sont les bienvenues ! Consultez [CONTRIBUTING.md](CONTRIBUTING.md) pour :
- Configuration de l'environnement
- Processus de contribution
- Standards de code

## 📝 Licence

MIT License
