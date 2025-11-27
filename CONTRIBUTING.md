# Guide de contribution

## Configuration de l'environnement

### 1. Cloner le repository
```bash
git clone <repo-url>
cd API-Backend
```

### 2. Installation automatique
```bash
# Rust et composants (automatique via rust-toolchain.toml)
cargo build

# Vérification
cargo test
```

### 3. Configuration Git
```bash
# Installation automatique des hooks
./scripts/setup-hooks.sh

# Ou manuellement
chmod +x .githooks/*
git config core.hooksPath .githooks
```

## Workflow de développement

### 1. Créer une branche
```bash
git checkout -b feature/nom-de-la-feature
```

### 2. Développement
```bash
# Formatage automatique
make fmt

# Vérification qualité
make lint

# Tests unitaires rapides
make test-unit

# Validation complète (recommandé avant commit)
make check-all
```

### 3. Commit
```bash
git add .
git commit -m "feat: description de la feature"
# Le pre-commit hook s'exécute automatiquement
```

### 4. Push et Pull Request
```bash
git push origin feature/nom-de-la-feature
# Créer une PR sur GitHub
```

## Standards de code

### Formatage
- **rustfmt** : Formatage automatique
- **Configuration** : Par défaut Rust

### Linting
- **clippy** : Linting strict (`-D warnings`)
- **Règles** : Toutes les warnings sont des erreurs

### Tests
- **Couverture** : Tests unitaires pour engine-core
- **Intégration** : Tests Windows pour platform-win
- **CI** : Tous les tests doivent passer

## Structure du projet

### Crates
- **`engine-core`** : Logique portable, tests unitaires
- **`platform-win`** : Implémentation Windows, tests d'intégration
- **`cli`** : Interface utilisateur, tests fonctionnels

### Conventions
- **Modules** : Un fichier par module
- **Tests** : Dans `tests/` pour les tests d'intégration
- **Documentation** : Doc comments sur les APIs publiques

## Ajout de fonctionnalités

### 1. Interface SystemApi
```rust
// Dans engine-core/src/platform.rs
#[async_trait]
pub trait SystemApi: Send + Sync {
    async fn nouvelle_methode(&self) -> anyhow::Result<Type>;
}
```

### 2. Implémentation Stub
```rust
// Dans engine-core/src/stub.rs
#[async_trait]
impl SystemApi for StubApi {
    async fn nouvelle_methode(&self) -> anyhow::Result<Type> {
        // Implémentation de test
    }
}
```

### 3. Implémentation Windows
```rust
// Dans platform-win/src/lib.rs
#[async_trait]
impl SystemApi for WinApi {
    async fn nouvelle_methode(&self) -> anyhow::Result<Type> {
        #[cfg(windows)]
        {
            // Implémentation Windows
        }
        #[cfg(not(windows))]
        {
            anyhow::bail!("WinApi only available on Windows");
        }
    }
}
```

### 4. Tests
```rust
// Dans engine-core/tests/
#[tokio::test]
async fn test_nouvelle_methode() {
    let eng = Engine::new(StubApi);
    let result = eng.nouvelle_methode().await;
    assert!(result.is_ok());
}
```

## Sécurité

### Validation des entrées
- **Chemins** : Utiliser `security::validate_inf_path`
- **Données** : Validation stricte des formats
- **Erreurs** : Messages d'erreur informatifs

### Tests de sécurité
```rust
#[test]
fn test_validation_securite() {
    // Test des cas limites
    // Test des chemins malveillants
    // Test des formats invalides
}
```

## CI/CD

### GitHub Actions
- **Linux** : Tests, formatage, linting
- **Windows** : Compilation, tests d'intégration
- **Artifacts** : Binaires Windows

### Validation locale
```bash
# Validation complète avant commit
make check-all

# Simulation CI complète
make ci-local

# Ou étape par étape
make fmt lint test-unit build-windows
```

## Documentation

### README
- **Mise à jour** : À chaque changement d'API
- **Exemples** : Code fonctionnel
- **Installation** : Instructions claires

### Code
- **Doc comments** : Sur toutes les APIs publiques
- **Exemples** : Dans les doc comments
- **Types** : Documentation des structures

## Questions ?

- **Issues** : Pour les bugs et demandes de features
- **Discussions** : Pour les questions générales
- **Code review** : Feedback constructif
