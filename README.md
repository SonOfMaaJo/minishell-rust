# Minishell en Rust 🦀

Un interpréteur de commandes (Shell) simple réalisé en Rust dans le cadre d'un apprentissage intensif des concepts système et de la sécurité mémoire. Ce projet implémente les bases d'un shell moderne avec une gestion rigoureuse de l'ownership et du système de types de Rust.

## 🚀 Fonctionnalités

- **Analyse Lexicale (Lexing) :** Découpage de l'entrée utilisateur en jetons typés (mots, opérateurs, redirections).
- **Gestion des Guillemets :** Support des arguments complexes entre guillemets simples `'` et doubles `"`.
- **Pipelines (`|`) :** Enchaînement de plusieurs commandes avec transfert sécurisé de l'ownership des flux Stdio.
- **Redirections de fichiers :**
  - Entrée : `<`
  - Sortie (écrasement) : `>`
  - Sortie (ajout) : `>>`
- **Signaux Système :** Gestion propre du `SIGINT` (Ctrl+C) via des types atomiques (`AtomicBool`) et de la fin de flux (Ctrl+D / EOF).
- **Architecture Modulaire :** Séparation claire entre le lexer, le parser et l'exécuteur.

## 🛠️ Concepts Rust Explorés

- **Ownership & Borrowing :** Gestion sécurisée des descripteurs de fichiers sans fuites ni accès concurrents.
- **Pattern Matching :** Utilisation intensive de `match` pour le parsing et la gestion des tokens.
- **Error Handling :** Utilisation idiomatique de `Result<T, E>` et d'énumérations pour supprimer tout risque de `panic!`.
- **Peekable Iterators :** Utilisation de `it.peekable()` pour anticiper les tokens futurs (redirections) sans les consommer.
- **Concurrency & Atomics :** Partage d'état sécurisé entre le handler de signal et la boucle principale via `Arc<AtomicBool>`.

## 📦 Installation et Utilisation

### Prérequis
- [Rust](https://www.rust-lang.org/tools/install) (cargo) installé.

### Lancement
```bash
git clone <votre-repo-url>
cd minishell
cargo run
```

### Exemples de commandes
```bash
minishell> ls -la | grep main.rs
minishell> ls -l > out.txt
minishell> cat < out.txt
minishell> echo "Hello Rust World" >> out.txt
minishell> exit
```

## 📂 Structure du Projet

```text
src/
├── main.rs    # REPL, gestion des signaux et logique d'exécution
├── lib.rs     # Déclaration des modules
├── lexing.rs  # Analyseur lexical
├── parser.rs  # Analyseur syntaxique (Peekable iterator)
└── utils.rs   # Fonctions utilitaires
```

## 📜 Rapport Détaillé
Un rapport technique approfondi au format PDF détaillant les choix d'implémentation et les défis techniques rencontrés est disponible dans le dossier du projet : `rapport_minishell.pdf`.
