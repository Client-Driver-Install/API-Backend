# Variables
CARGO = cargo
TARGET_WIN = x86_64-pc-windows-gnu
RELEASE_FLAGS = --release

.PHONY: fmt lint test test-unit test-integration build build-linux build-windows check-all ci-local clean watch help

# Formatage du code
fmt:
	$(CARGO) fmt --all

# Linting strict
lint:
	$(CARGO) clippy --all-targets --all-features -- -D warnings

# Tests complets
test:
	$(CARGO) test --all

# Tests unitaires uniquement (rapide)
test-unit:
	$(CARGO) test --all --lib
	$(CARGO) test --package engine-core --test engine
	$(CARGO) test --package engine-core --test security

# Tests d'intégration (nécessite Windows)
test-integration:
	@echo "⚠️  Les tests d'intégration nécessitent Windows"
	@echo "Utilisez: cargo test --target $(TARGET_WIN)"

# Build natif Linux
build-linux:
	$(CARGO) build $(RELEASE_FLAGS)

# Build Windows (cross-compilation)
build-windows:
	$(CARGO) build $(RELEASE_FLAGS) --target $(TARGET_WIN)

# Build par défaut (Linux)
build: build-linux

# Vérification complète avant commit
check-all: fmt lint test-unit build-windows
	@echo "✅ Tous les checks sont passés !"

# Simulation du CI en local
ci-local:
	@echo "🔍 Simulation CI/CD..."
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --all-targets --all-features -- -D warnings
	$(CARGO) test --all --lib
	$(CARGO) build $(RELEASE_FLAGS) --target $(TARGET_WIN)
	@echo "✅ CI local réussi !"

# Nettoyage des artefacts
clean:
	$(CARGO) clean

# Auto-rebuild (nécessite cargo-watch: cargo install cargo-watch)
watch:
	@command -v cargo-watch >/dev/null 2>&1 || { echo "cargo-watch non installé. Installez-le avec: cargo install cargo-watch"; exit 1; }
	cargo-watch -x "check" -x "test --lib" -x "clippy"

# Aide
help:
	@echo "Commandes disponibles:"
	@echo "  make fmt              - Formater le code"
	@echo "  make lint             - Linter le code (strict)"
	@echo "  make test             - Tous les tests"
	@echo "  make test-unit        - Tests unitaires rapides"
	@echo "  make test-integration - Tests d'intégration (Windows)"
	@echo "  make build            - Build Linux"
	@echo "  make build-linux      - Build Linux explicite"
	@echo "  make build-windows    - Build Windows (cross-compilation)"
	@echo "  make check-all        - Validation complète avant commit"
	@echo "  make ci-local         - Simulation CI/CD local"
	@echo "  make clean            - Nettoyer les artefacts"
	@echo "  make watch            - Auto-rebuild (cargo-watch requis)"
	@echo "  make help             - Afficher cette aide"
