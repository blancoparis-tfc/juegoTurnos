# AGENTS.md

Las instrucciones para agentes de este repositorio viven en [`AGENTES.md`](AGENTES.md) (en español, como todo el repo). Léelo; está declarado también en `opencode.json` → `instructions`.

Resumen mínimo:

- Crate Rust único en la raíz del repo (`Cargo.toml`, `src/main.rs`); todos los comandos de cargo se ejecutan aquí.
- Desarrollo guiado por documentos numerados en `doc/` — la especificación manda sobre recuerdos de APIs (Bevy fijado en 0.20.1).
- Verificar cada paso con `cargo run --features bevy/dynamic_linking`; tests con `cargo test` (nunca `DefaultPlugins` en tests).
- Identificadores, comentarios y logs en español. Planes de sesión en `doc/todo/opencode/`.
- Al documentar: diagramas y tableros hexagonales de ejemplo en **SVG separados compatibles con Zed** (hoja de estilo y verificación en `AGENTES.md` → «Documentación visual»).
