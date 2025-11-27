#!/bin/bash

# Script d'installation des hooks Git

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
HOOKS_DIR="$PROJECT_ROOT/.githooks"

# Couleurs pour l'affichage
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}🔧 Configuration des hooks Git...${NC}"

# Rendre les hooks exécutables
if [ -d "$HOOKS_DIR" ]; then
    chmod +x "$HOOKS_DIR"/*
    echo -e "${GREEN}✓ Hooks rendus exécutables${NC}"
else
    echo "Erreur: Le dossier .githooks n'existe pas"
    exit 1
fi

# Configurer Git pour utiliser .githooks
cd "$PROJECT_ROOT"
git config core.hooksPath .githooks
echo -e "${GREEN}✓ Git configuré pour utiliser .githooks${NC}"

echo -e "${GREEN}✅ Hooks Git installés avec succès !${NC}"
echo ""
echo "Hooks disponibles:"
echo "  - pre-commit  : Formatage, linting, tests unitaires"
echo "  - pre-push    : Validation complète + build Windows"

