# Plan 065 — Tests, documentación y diagramas de la persistencia de campaña

> Fecha: 2026-12-11 · Estado: ✅ completado · Puerta de entrada: OK explícito del humano
> («puedes crear save_systems.rs, crear los test y la documentacion necesario, generar los
> diagramas svg» → tras clarification: se mantiene `src/save_system.rs` sin renombrar, ruta
> fija de guardado con limpieza en tests, y el mapa de arquitectura se sincroniza en esta
> sesión).

## Contexto

`src/save_system.rs` ya existe y está montado en `main.rs` (recurso `DatosCampana`, mensajes
`EventoGuardarCampana`/`EventoCargarCampana`, sistemas `detectar_input_guardado`,
`sistema_guardar_campana` y `sistema_cargar_campana` en `Update`), siguiendo el doc 015
(`doc/Parte1-Esqueleto/015-persistencia-camapaña-serde-ron.md`). Pero:

- no tiene **ningún test**;
- no tiene batería documentada en `doc/tests/` ni SVGs;
- `doc/arquitectura/readme.md` no lo menciona (el mapa se quedó antes del 015).

## Decisiones (acordadas con el humano)

1. **Sin renombrar**: el módulo sigue siendo `src/save_system.rs` (singular).
2. **Sin cambios de código de producción**: los tests usan la ruta fija `campana_guardad.ron`
   y la limpian al terminar (borrado del fichero tras cada test que toca disco). El typo
   `campana_guardad.ron` (doc 015 dice `campana_guardada.ron`) se deja como está; se anota.
3. **Mapa de arquitectura**: se sincroniza en esta sesión (módulo, recurso, structs, 2
   mensajes y 3 sistemas con `archivo:línea` reales + figuras afectadas).

## Fase 0 — Base

- [x] — 2026-12-11 `cargo test` → **170/170** antes de tocar nada.

## Fase A — Tests en `src/save_system.rs`

Patrón: `App + MinimalPlugins` (nunca `DefaultPlugins`), teclado con
`ButtonInput::<KeyCode>::default()` + `press` (igual que `espacio_emite_evento_fin_de_turno`
en `game_systems`), y limpieza del `.ron` al final de cada test que escribe en disco.

- [x] — 2026-12-11 Test `f5_emite_evento_guardar_campana`.
- [x] — 2026-12-11 Test `f9_emite_evento_cargar_campana`.
- [x] — 2026-12-11 Test `otra_tecla_no_emite_nada`.
- [x] — 2026-12-11 Test `solo_guarda_unidades_del_bando_jugador`.
- [x] — 2026-12-11 Test `nombra_al_heroe_y_numera_los_veteranos`.
- [x] — 2026-12-11 Test `copia_la_tesoreria_y_asigna_fatiga`.
- [x] — 2026-12-11 Test `escribe_el_archivo_ron_en_disco`.
- [x] — 2026-12-11 Test `ida_y_vuelta_guardar_cargar_restaura_estado`.
- [x] — 2026-12-11 Test `archivo_corrupto_o_ausente_no_rompe_nada`.
- [x] — 2026-12-11 Test `sin_eventos_no_toca_disco_ni_recursos`.
- [x] — 2026-12-11 `cargo test` completo en verde: **180/180** (los 10 nuevos pasan; los 5
      warnings son preexistentes, incluido el `Err(e)` sin usar en `save_system.rs:166`).
      Los tests con disco se serializan con un mutex global (`GuardiánDisco`) porque comparten
      la ruta fija `RUTA_GUARDADO`.

## Fase B — Batería documentada y SVGs

- [x] — 2026-12-11 Un SVG por test (regla 1:1), prefijo `save-` en `doc/tests/bateria-tests/`,
      hoja de estilo común (fondo `#0f172a`, acentos cian/ámbar/verde, hex pointy-top radio 15
      donde aplique). 10 SVGs en `doc/tests/bateria-tests/save-*.svg`.
- [x] — 2026-12-11 `doc/tests/bateria-tests-save-system.md` con el formato de las baterías
      existentes (intro, «Cómo ejecutarlos», tabla de andamiaje, tabla Test/Qué comprueba/Por
      qué importa/Figura).
- [x] — 2026-12-11 Verificación: cada SVG parsea como XML y tiene `viewBox`; rutas del md
      resueltas; `verificar-1a1.py` en verde (180↔180); revisión visual en navegador (servidor
      local + capturas, sin recortes ni glifos tofu).

## Fase C — Mapa de arquitectura

- [x] — 2026-12-11 `doc/arquitectura/readme.md`: filas para `save_system` (recurso `DatosCampana`,
      structs `VeteranoGuardado`, mensajes, 3 sistemas) con líneas reales de `src/`. Se
      sincronizó también el rezago anterior: el mapa entró `environment_system` (planes
      059–063) y las deudas 13 y 14; fotografía del 2026-12-11 con 180 tests.
- [x] — 2026-12-11 Figuras afectadas: `mapa-general.svg` (cajas nuevas de `environment_system`
      y `save_system`, panel de deudas, recuentos de `main.rs`) y `recursos-y-mensajes.svg`
      (6 recursos y 7 mensajes); ambas verificadas visualmente en navegador.
- [x] — 2026-12-11 Greps del pie del doc cuadran con las tablas: 40 derives (24 propios + 16
      andamios) y 14 registros de producción en `main.rs` (5 `init_resource` + 7 `add_message`
      + 2 `add_systems`).

## Fase D — Cierre

- [x] — 2026-12-11 `TODO.md`: marcar «Crear sistema de guardado de partidas», «Implementar
      carga de partidas guardadas» y «Testear carga/guardado de partidas» (con fecha y
      referencia al plan 065); nota del typo de ruta en la propia casilla y en la de
      dependencias `serde`/`ron` actualizada.
- [x] — 2026-12-11 Firma de este archivo con fecha.