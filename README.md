# universal_ui

Starter Rust UI natif WebSocket, sans React, sans JSON/RON à la main.

## Structure
- `shared/` : types AST UI, RPC, expressions symboliques
- `server/` : Axum + builder Rust + registre d’actions
- `client_wasm/` : runtime WASM, rendu DOM, transport WS

## Build & run

1. Compilez le serveur :
   ```bash
   cd server
   cargo run
   ```
2. Compilez le client WASM (avec [trunk](https://trunkrs.dev/)) :
   ```bash
   cd client_wasm
   trunk build --release
   ```
3. Ouvrez `index.html` dans votre navigateur (ou servez-le via un serveur statique).

## Démo
- Page d’accueil avec champ texte, bouton conditionnel, et patch d’état.
- Tout passe par WebSocket, protocole minimal.

---
Pour toute évolution, voir le README_explain.md.
