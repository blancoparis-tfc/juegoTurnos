# Plan 080 — Escenario inicial conmutable: ventaja para la IA («el capitán») con flag en código

> Fecha: 2026-12-12 · Estado: **completado** (2026-12-12) · Decisiones confirmadas por el humano el 2026-12-12
> (sesión en modo plan, herramienta de preguntas): (1) el escenario de ventaja es **el capitán
> emboscado** (un solo enemigo: velocidad 16, `[Cabelleria]`, `Montana`, 65 HP / 20 daño / 7 def,
> misma casilla `(1,0)`); (2) el defecto del flag es `Actual` (los 10 tests de escena siguen
> verdes); (3) **batería mínima de 3 tests** para el escenario nuevo.

## Contexto verificado (2026-12-12)

- Escena actual: `configurar_escena` (`src/main.rs:124`) spawnea `Camera2d` + un único enemigo en
  `(1,0)`: 50/50 HP, velocidad 12, PA 2/2, 18/5, rango 1, `[Distancia]` («debil contra tu héroe»),
  `Elevacion::Llanura`, malla roja Z=10 y `Experiencia::default()`.
- Reserva del jugador (cadena `Startup`): héroe en `(0,1)` velocidad 15 `[InfanteriaLigera]` y
  soldado en `(0,2)` velocidad 10 → la línea de tiempo de hoy es **héroe → enemigo → soldado**.
- Combate (GDD): triángulo de rasgos ×1.25 (`Cabelleria` vence a `InfanteriaLigera`), bono de
  altura +15% por `nivel()` de `Elevacion` y defensa por terreno del tablero.
- Regla 1:1: cada test necesita fila + figura en su batería → 3 filas y 3 SVGs `main-<test>.svg`
  nuevas en `doc/tests/bateria-tests-main.md` (que anuncia «10 tests»).
- El mapa de arquitectura cita `configurar_escena` en `main.rs:119` (fila del sistema) y el spawn
  del enemigo en `main.rs:132` (fila de `Unidad`): el refactor desplaza ambas líneas → sync
  quirúrgico de esas dos filas y de la cita del 024 en `doc/Parte2-motor-ia/readme.md`.

## Decisiones (de la conversación en modo plan)

1. **Escenario**: «el capitán emboscado» — misma `(1,0)` y PA 2/2, pero velocidad **16** (abre la
   batalla antes que el héroe), **`[Cabelleria]`** (ventaja de triángulo contra el héroe),
   **`Elevacion::Montana`** (+15% de altura) y **65/65 HP con 20 de daño / 7 de defensa**.
2. **Flag**: enum local `EscenarioInicial { #[default] Actual, IaConVentaja }` +
   `const ESCENARIO_INICIAL: EscenarioInicial = EscenarioInicial::Actual;` — conmutación a mano en
   código; no vive en el `.ron` ni en configuración.
3. **Métodos**: `spawn_enemigo_actual` y `spawn_enemigo_con_ventaja`; `configurar_escena` conserva
   su firma y despacha con `spawn_unidades_del_escenario(ESCENARIO_INICIAL, …)`.
4. **Tests**: 3 en `main::tests` que llaman al despachador directamente (sin tocar el `const`):
   perfil del capitán · `Actual` conserva al enemigo del doc 010 · el capitán abre la línea de
   tiempo. Andamiaje one-shot `LanzarEscenario` + `sistema_lanzar_escenario` (`MinimalPlugins`).
5. Commit único de toda la tanda (código + batería + docs + mapa).

## Tareas

- [x] **T1.** Fichero del plan en el repo + espejo en `C:\Users\blanc\.opencode\plan` — 2026-12-12.
- [x] **T2.** `src/main.rs`: enum + `const ESCENARIO_INICIAL` + refactor de `configurar_escena` +
   los dos métodos `spawn_enemigo_*` y el despachador `spawn_unidades_del_escenario` — 2026-12-12.
   Matiz: el enum lleva `#[allow(dead_code)]` razonado porque `IaConVentaja` solo se construye en
   tests (el `const` de producción es `Actual`); efecto colateral bueno: el aviso preexistente
   «variant `Montana` is never constructed» desaparece (el capitán la construye).
- [x] **T3.** Los 3 tests: `el_capitan_con_ventaja_lleva_su_perfil`,
   `el_escenario_actual_sigue_generando_al_enemigo_de_always` y
   `el_capitan_abre_la_linea_de_tiempo` — 2026-12-12 (andamiaje `LanzarEscenario` +
   `sistema_lanzar_escenario` one-shot y helper `spawn_unitaria(app, velocidad)`).
- [x] **T4.** `doc/tests/bateria-tests-main.md`: 3 filas + 3 bloques de figura + recuentos 10→13 y
   250→276; los 3 SVGs `main-<test>.svg` (estilo de la casa: XML + `viewBox`, `medir-svg.py` y
   revisión visual en navegador) — 2026-12-12. Extra: fila de andamiaje de `LanzarEscenario` y
   recuento «Seis piezas» → «Nueve piezas» (estaba desactualizado desde antes de esta tanda).
- [x] **T5.** Sync de docs: mapa de arquitectura (fila de `configurar_escena` → `main.rs:141` con
   el despacho por escenario y batería 13; fila de `Unidad` → spawns `main.rs:165`/`main.rs:212`;
   fila de `Elevacion` → `Montana` del capitán; párrafo de cabecera → fotografía del plan 080;
   grep del pie → 20 andamios / 50 líneas con `LanzarEscenario`) + `doc/Parte2-motor-ia/readme.md`
   (recuento 276 y cita `main.rs:141`) + `TODO.md` (fila de spawn de unidades y recuento 276 con
   `main.rs` 13) — 2026-12-12.
- [x] **T6.** Verificación: `cargo test` **276 passed / 0 failed**; `cargo check
   --features bevy/dynamic_linking` con **6 warnings** (uno menos que la línea base de 7:
   `Montana` ya se construye; sin warnings nuevos); `verificar-1a1.py` **EN VERDE** (282 figuras /
   276 citas, main 13/13); los 3 SVGs parsean como XML con `viewBox` y pasan `medir-svg.py`;
   revisión visual en navegador de las tres figuras — 2026-12-12.
- [x] **T7.** Firmar este plan + commit único de toda la tanda — 2026-12-12 (firmado dentro del
   mismo commit, convención del plan 078/079). Push a `origin`: no, a decisión del humano.

## Fuera de alcance (queda apuntado)

- Smoke con `cargo run` conmutando el `const` a `IaConVentaja` (abriría ventana): opcional, a
  decisión del humano.
- Push a `origin/main`: a decisión del humano (como en tandas anteriores).