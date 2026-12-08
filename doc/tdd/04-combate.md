# 04 — Combate

`src/combat_system.rs` implementa la resolución de ataques: triángulo de rasgos,
bono de altura, flanqueo colectivo, suelo de daño y reparto de XP. Está
**montado en el `App`, testado (20 tests) y conectado al juego real**: desde el
plan 044 el clic sobre un enemigo **adyacente** hace que
`sistema_movimiento_tactico` emita `EventoAtaque`, y desde el 046 la cadena
completa ocurre en la app real — el enemigo de prueba del doc 010 (50 HP) muere
en 2 clics del héroe y `gestionar_bajas` borra su ficha (verificado en ejecución y
cubierto end-to-end por `el_enemigo_de_la_escena_muere_en_dos_golpes`, plan 047).
Las reglas canónicas viven en [GDD 03](../gdd/readme.md) y la teoría en
[`doc/conceptos/sistema_combate/`](../conceptos/sistema_combate/readme.md).

![Pipeline de resolución de un ataque](assets/04-combate/pipeline-resolucion.svg)

## Piezas implementadas

| Pieza | Línea | Qué es |
|---|---|---|
| `RasgoCombate` | `:15` | enum `Copy` de 1 byte: `InfanteriaLigera`, `Distancia`, `Cabelleria` |
| `PerfilCombate` | `:25` | `dano_base`, `defensa_base`, `rasgos: Vec<RasgoCombate>` (híbridos), `bando_jugador` — inmutable durante la partida |
| `Experiencia` | `:35` | `xp_actual` + `nivel` (con `Default`; la subida de nivel aún no existe) |
| `Elevacion` | `:44` | `Llanura=0`, `Colina=1`, `Montana=2` con `nivel()` (`:54`) |
| `EventoAtaque` | `:66` | `{ atacante, defensor }` — desacopla la decisión de ataque de su cálculo |
| `EventoUnidadEliminada` | `:75` | `{ victima, asesino }` — lo emite `procesar_combate` al matar |

## El pipeline de `procesar_combate` (`:90`)

Por cada `EventoAtaque` pendiente (cursor propio del `MessageReader`):

1. **Ventaja de rasgo** — `tiene_ventaja_rasgo` (`:177`): Infantería Ligera >
   Distancia > Caballería > Infantería Ligera. Basta un par con ventaja entre los
   rasgos de atacante y defensor (híbridos incluidos): **multiplicador +0.25**.
2. **Altura** — si `elev_atk.nivel() > elev_def.nivel()`: **+0.15** (GDD Sección 2).
3. **Flanqueo colectivo** — `verificar_flanqueo_colectivo` (`:196`): si algún
   aliado del atacante ocupa una casilla vecina al objetivo con un rasgo que el
   atacante **no** tiene, la defensa del objetivo pasa a **0** (GDD Sección 6).
4. **Daño final**: `(dano_base × multiplicador).round() − defensa`, con **mínimo
   1** (`.max(1)`, el suelo de daño: un defensor muy tanque no puede curarse).
5. **Vida y XP**: `vida_actual −= daño`; el atacante gana **+50 XP** si fue el
   golpe de gracia (y se emite `EventoUnidadEliminada`) o **+10 XP** por combatir.

Las trazas ⚔️/⛰️ de los bonos están a nivel `trace` a propósito (visibles solo
con `RUST_LOG = "hex_tactics=trace"`).

## `gestionar_bajas` (`:226`)

Consume `EventoUnidadEliminada` y despawna a la víctima con `commands` (aplicado
en `ApplyDeferred`). Separado a propósito: otros consumidores del mensaje
(contadores, IA futura) pueden leerlo sin enterarse del despawn. **Ojo**: el
despawn **no purga `ColaIniciativa`** — una unidad muerta puede seguir «teniendo
el turno» hasta que el doc 011 (`limpiar_cola_iniciativa`) exista; hoy la única
protección es que las queries de los sistemas fallan con `get`/`get_mut` sobre
entidades despawneadas.

## Qué falta (diseñado, no implementado)

Contraataque como sistema propio (doc 012), combate a distancia con rango y
proyección de línea (doc 013), bonos de terreno (doc 014) y subida de nivel con
desbloqueo de rasgos (docs 017–018) — todos pendientes en `TODO.md` y marcados
📝 en el GDD.

## Verificación

20 tests en [la batería de combate](../tests/bateria-tests-combat-system.md):
rasgos (ventaja, simetría inversa, híbridos), altura, flanqueo (activación y
deduplicación de rasgos), suelo de daño, last-hit con XP y mensaje de muerte,
cursor del reader y el despawn de `gestionar_bajas`.