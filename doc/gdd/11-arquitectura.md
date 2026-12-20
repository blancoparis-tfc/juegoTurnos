# 11 — Arquitectura como soporte del diseño

> Pasos de origen: 037 (arquitectura maestra), 038 (binario de distribución)

Este GDD no duplica 037: solo fija las decisiones de 037/038 que son *contrato de diseño* (dónde vive cada sistema y cómo se distribuye el juego). El detalle completo está en [`doc/Parte4-arquitectura/037`](../Parte4-arquitectura/).

## 🗺️ Mapa de módulos objetivo

Una mecánica del GDD = un módulo en `src/`. El objetivo final (17 archivos):

| Módulo | Mecánica del GDD |
|---|---|
| `main.rs` | registro de estados, eventos, recursos y sistemas — hoy registra 37 sistemas, 8 recursos, 9 mensajes y `init_state::<EstadoPartida>()` (planes 041–094); el mapa procedural (022) y la máquina de estados `EnCombate`/`Victoria`/`Derrota` (027) ya llegan |
| `hex_grid.rs` | 01 (geometría, distancias, a_pixel) ✅ |
| `game_systems.rs` | 02 (unidad, cola de iniciativa, turnos, oleadas) ✅ (oleadas 030, plan 094) |
| `pathfinding_system.rs` | 07 (A* con costes terreno/clima) |
| `combat_system.rs` | 03/04 (daño, contraataque, flanqueo, XP, niveles) ✅ |
| `environment_system.rs` | 06 (día/noche, clima, rango efectivo) ✅ |
| `ai_system.rs` | 07 (IA por prioridades) |
| `skills_system.rs` | 03 (habilidades por rasgo) |
| `render_system.rs` | 01/09 (mapa, mallas, indicadores ✅; barras de vida 026 ✅) |
| `camera_system.rs` | 09 (WASD + zoom) |
| `vfx_system.rs` | 03 (textos flotantes) |
| `ui_system.rs` | 09 (HUD superior ✅ 019; inferior 032 📝) |
| `audio_system.rs` | 10 (banco SFX, música, fades) |
| `battle_end_system.rs` | 08 (estados EnCombate/Victoria/Derrota) ✅ (027, plan 089; el ciclo de mapas 028 ✅ planes 092/094; la tienda 029 vive en `shop_system.rs`) |
| `shop_system.rs` | 05 (tienda 1/2/3) ✅ (plan 093) |
| `save_system.rs` | 04 (campaña RON, F5/F9) ✅ |
| `map_generator.rs` | 01 (mapas procedurales por semilla) |

Módulos reales hoy (15): `main.rs`, `hex_grid.rs`, `game_systems.rs`, `pathfinding_system.rs`,
`combat_system.rs`, `environment_system.rs`, `ai_system.rs`, `render_system.rs`,
`camera_system.rs`, `vfx_system.rs`, `ui_system.rs`, `battle_end_system.rs`, `shop_system.rs`,
`save_system.rs` y `map_generator.rs` — el resto, 📝.

## 🔄 Flujo de ejecución (3 fases, de 037)

1. **Startup**: cargar `.ogg` a `BancoSonidos`, arrancar música con fade in, construir HUD y cámara, generar mapa procedural (**radio 4 → 61 hexágonos**), desplegar `DatosCampana` + oleada enemiga, calcular `ColaIniciativa`.
2. **Update en `EnCombate`**: entrada del jugador (hover A*, clic, `H`) → IA (pulso 0.6 s) → cada impacto emite `EventoTextoFlotante` + `EventoSonido` y actualiza `BarraVidaRelleno`.
3. **Transición de campaña**: victoria → +100 Oro, guardado RON, fade out, tienda (`1/2/3`) → `ENTER` → cadena `.chain()` de limpieza/curación +30/semilla nueva/oleada enemiga (030)/despliegue.

## ⚠️ Desviaciones del doc 037 frente al proyecto real

- 037 fija `bevy = "0.15"` y `edition = "2021"`: **el repo manda Bevy 0.20.1 y edition 2024** (AGENTS.md). El GDD registra la versión real; las APIs de los docs de paso se interpretan contra 0.20.1.
- 037 dibuja el crate en subcarpeta `hex_tactics/`: desde 2026-11-29 el crate vive en la **raíz del repo**.
- 037 añade `rand = "0.8"` como dependencia: no está en `Cargo.toml` — el generador del 022 usa
  ondas `sin()` deterministas por semilla (planes 075/078), no hace falta `rand`.

## 📦 Distribución (038)

- `cargo build --release` con perfil: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`.
- **Regla crítica**: sin la feature `dynamic_linking` en el build final (el exe buscaría DLLs de Bevy). El comando de desarrollo `cargo run --features bevy/dynamic_linking` es solo para desarrollo.
- **Regla de oro**: Bevy no incrusta assets — el paquete es `ejecutable + assets/` en el mismo directorio (`assets/audio/*.ogg`, fuentes, sprites). `campana_guardad.ron` (nombre real en código; el doc 015 escribía `campana_guardada.ron`, deuda 14 del mapa) no se empaqueta: se crea al primer F5/victoria.
- Verificación de paquete: carpeta temporal limpia → arranca, se ve mapa procedural, suena la música con fade in, F5 guarda.
