# Plan 084 - Manual de usuario de Hex Tactics

> Fecha: 2026-12-14 · Estado: **completado** (2026-12-14) · Tarea solo documental: no toca `src/`.
> Decisiones confirmadas por el humano el 2026-12-14: (1) ubicación `doc/manual-usuario/`;
> (2) alcance: **solo lo jugable hoy** (✅ del GDD) con sección «próximamente»;
> (3) profundidad: manual completo; (4) 3 SVGs nuevos — el bucle de juego **se enlaza** al
> existente (`doc/gdd/assets/readme/bucle-juego.svg`), no se redibuja; (5) `Readme.md` raíz
> renovado entero (estado actual + enlace al manual).

## Contexto verificado (2026-12-14, grep directo en `src/`)

- **Controles reales**: WASD/flechas (paneo), rueda (zoom), `C` (recentra traslación), clic
  izquierdo (mover/atacar/bloquear), `Espacio` (fin de turno), `F5`/`F9` (guardar/cargar).
  `H`, `1/2/3` y `M` **no existen** (📝 en el GDD) → solo van a «próximamente».
- **HUD real** (`ui_system.rs:100-138`): barra superior «Oro | Ronda | Momento | Clima +
  [Espacio] Fin Turno [F5] Guardar» y ficha de la unidad activa (bando, nivel + XP/umbral,
  PV, PA, ataque, defensa, alcance, rasgos).
- **Combate** (`combat_system.rs:141-232`): triángulo de rasgos +25 % (InfanteríaLigera >
  Distancia > Cabelleria > InfanteríaLigera, más la arista Anticaballeria > Cabelleria),
  altura +15 %, lluvia ×0.80 al rasgo Distancia, contraataque ×0.75 (solo a distancia 1 y
  si la víctima sobrevive), flanqueo colectivo anula defensa y cobertura, daño
  `round(base × multiplicadores) − defensa_efectiva` con suelo 1. XP: +10 por golpe, +50 de
  bonus al last-hit.
- **Terreno**: movimiento llanura/casa 1 PA, bosque 2 (3 en lluvia), montaña 2, agua
  infranqueable; defensa bosque +5, montaña +8, agua −3, llanura/casa 0
  (`pathfinding_system.rs:9-24`, `environment_system.rs:71-79`).
- **Economía** (`game_systems.rs:301-337`): ingresos **simulados** +30/ronda (3 casas × 10,
  «luego vendrá del tablero»), mantenimiento por tropa (los héroes pagan 0), suelo 0 con
  aviso de bancarrota; los PA se recargan completos cada ronda.
- **Entorno** (`environment_system.rs`): día/noche alterna cada 3 rondas; clima
  Despejado/Lluvia/Niebla; de noche o con niebla los arqueros solo disparan a 1 casilla.
- **Guardado** (`save_system.rs:13`): `F5` → `campana_guardad.ron` (raíz del repo, ruta
  fija); `F9` carga; sobreviven las unidades del jugador (veteranos: XP, nivel, rasgos,
  heridas) y la tesorería; archivo ausente/corrupto → `tracing::error!` sin panic.
- **IA enemiga** (`ai_system.rs`): pulso de 0.6 s; prioridades 1) atacar al objetivo de
  menos vida a tiro, 2) avanzar con A* hacia el enemigo más cercano, 3) fin de turno.
- **Progresión** (`combat_system.rs:340-358`): umbral `100 × (nivel + 1)` con excedente
  conservado; héroes +15 PV / +4 daño / +2 defensa, regulares +10 / +3 / +1; curación
  «adrenalina» +10 topada en vida máxima; rasgos en nivel 2 (todas las tropas, segunda
  especialización) y nivel 4 (solo héroes).
- **Escena inicial** (`ESCENARIO_INICIAL = Actual`): héroe «Comandante» 100 PV / 25 daño /
  vel 15 / `[InfanteriaLigera]` en `(0,1)`; «Arquero Recluta» 60 PV / 15 daño / vel 10 /
  `[Distancia]` en `(0,2)`; enemigo del doc 010 50 PV / 18 daño / 5 defensa / vel 12 /
  `[Distancia]` en `(1,0)` (en el mapa procedural pisa Bosque).
- **Ejemplo jugado** (test `el_enemigo_de_la_escena_muere_en_tres_golpes`): el héroe pega
  `round(25 × 1.25) − (5 + 5 bosque) = 21` por golpe: 50 → 29 → 8 → 0, y suma 10+10+50 =
  70 XP. Es el ejemplo real que ilustra el SVG de combate.
- **Mapa**: procedural radio 4 (61 hexágonos), semilla `(nivel_campaña + 1) × 1042`,
  biomas llanura/bosque/montaña/agua y 5 zonas seguras de despliegue.

## Fase 1 — Manual y SVGs

- [x] `doc/manual-usuario/readme.md` con las secciones acordadas (pitch, arrancar,
      controles, primera batalla con terreno y entorno, combate, HUD, progresión,
      guardado, IA enemiga, próximamente, para profundizar) — 2026-12-14
- [x] 3 SVGs en `doc/manual-usuario/assets/readme/`: `controles.svg`,
      `ejemplo-combate.svg`, `hud.svg` (hoja de estilo común del repo) — 2026-12-14
- [x] Enlace al bucle existente `doc/gdd/assets/readme/bucle-juego.svg` (no redibujar) — 2026-12-14
- [x] Verificación: los 3 SVGs parsean como XML y tienen `viewBox`; todas las rutas
      `![]()` y enlaces del md resuelven a fichero existente — 2026-12-14 (0 rotos)
- [x] Revisión visual en navegador de los 3 SVGs (recortes, solapes, glifos tofu),
      capturas en `.playwright-mcp/` — 2026-12-14 (colisión de etiquetas en
      `ejemplo-combate.svg` corregida: etiquetas a los lados de los hexes)

## Fase 2 — Readme raíz y cierre

- [x] `Readme.md` renovado: estado actual (295 tests, cámara/IA/HUD/guardado/procedural
      cableados) + enlace al manual de usuario — 2026-12-14
- [x] `cargo test` completo en verde (295) como sanity (no hay cambios de código) — 2026-12-14
- [x] Firmar las casillas de este plan con fecha — 2026-12-14
- [x] Commit único: `docs: manual de usuario completo con 3 SVGs y Readme raíz renovado (plan 084)` — 2026-12-14