# 04 — Combate

`src/combat_system.rs` implementa la resolución de ataques: triángulo de rasgos,
bono de altura, flanqueo colectivo, suelo de daño y reparto de XP. Está
**montado en el `App`, testado (35 tests) y conectado al juego real**: desde el
plan 044 el clic sobre un enemigo hace que `sistema_movimiento_tactico` emita
`EventoAtaque` — desde el 056 (doc 013) también a distancia 2+ mientras quepa en el
**alcance efectivo** (de noche o con Niebla el arquero recorta a 1, doc 014 §3) — y
desde el 054 (doc 012) la víctima supervivente a distancia 1
**contraataca**; desde el 046 la cadena completa ocurre en la app real — el
enemigo de prueba del doc 010 (50 HP) muere en 3 golpes del héroe (21 de daño
por golpe sobre el mapa procedural del plan 078) y `gestionar_bajas` borra su
ficha (verificado en ejecución y cubierto end-to-end por
`el_enemigo_de_la_escena_muere_en_tres_golpes`, plan 047 readaptado en 078).
Las reglas canónicas viven en [GDD 03](../gdd/readme.md) y la teoría en
[`doc/conceptos/sistema_combate/`](../conceptos/sistema_combate/readme.md).

![Pipeline de resolución de un ataque](assets/04-combate/pipeline-resolucion.svg)

## Piezas implementadas

| Pieza | Línea | Qué es |
|---|---|---|
| `RasgoCombate` | `:16` | enum `Copy` de 1 byte: `InfanteriaLigera`, `Distancia`, `Cabelleria` |
| `PerfilCombate` | `:26` | `dano_base`, `defensa_base`, `rasgos: Vec<RasgoCombate>` (híbridos), `bando_jugador` y `rango_ataque` (doc 013) — inmutable durante la partida |
| `Experiencia` | `:37` | `xp_actual` + `nivel` (con `Default`; la subida de nivel aún no existe) |
| `Elevacion` | `:46` | `Llanura=0`, `Colina=1`, `Montana=2` con `nivel()` (`:56`) |
| `EventoAtaque` | `:68` | `{ atacante, defensor, es_contraataque }` — desacopla la decisión de ataque de su cálculo; la bandera evita cadenas infinitas de respuesta (doc 012) |
| `EventoUnidadEliminada` | `:78` | `{ victima, asesino }` — lo emite `procesar_combate` al matar |

## El pipeline de `procesar_combate` (`:93`)

Por cada `EventoAtaque` pendiente (cursor propio del `MessageReader`): si el
atacante o el defensor ya no existen (despawn el mismo fotograma, p. ej. por un
contraataque previo), el golpe se descarta con `let Ok(..) else continue`.

1. **Ventaja de rasgo** — `tiene_ventaja_rasgo` (`:221`): Infantería Ligera >
   Distancia > Caballería > Infantería Ligera. Basta un par con ventaja entre los
   rasgos de atacante y defensor (híbridos incluidos): **multiplicador +0.25**.
   Se aplica también al contraataque (lo hereda).
2. **Altura** — si `elev_atk.nivel() > elev_def.nivel()`: **+0.15** (GDD Sección 2).
3. **Lluvia** — si el atacante tiene rasgo `Distancia` y el clima es `Lluvia`: el
   multiplicador se **multiplica por ×0.80** (`multiplicador_dano_distancia`, doc 014
   §2: cuerdas de arco mojadas y viento); el melee y los demás climas no tocan nada.
4. **Penalización de contraataque** — si `evento.es_contraataque`: el
   multiplicador se **multiplica por ×0.75** (defenderse resta potencia, GDD 03).
5. **Flanqueo colectivo** — `verificar_flanqueo_colectivo` (`:260`): si algún
   aliado del atacante ocupa una casilla vecina al objetivo con un rasgo que el
   atacante **no** tiene, la defensa del objetivo pasa a **0** (GDD Sección 6).
   **Los contraataques no flaquean** (la guarda se salta la comprobación).
6. **Daño final**: `(dano_base × multiplicador).round() − defensa total`, con
   **mínimo 1** (`.max(1)`, el suelo de daño: un defensor muy tanque no puede
   curarse). La **defensa total** es `(defensa_base + bono de terreno del
   defensor).max(0)`: `obtener_bono_defensa_terreno` da Bosque **+5**, Montaña
   **+8**, Agua **−3** (Llanura y Casa 0; doc 014 §2) y el flanqueo la pone a 0.
7. **Vida y XP**: `vida_actual −= daño`; el atacante gana **+50 XP** si fue el
   golpe de gracia (y se emite `EventoUnidadEliminada`) o **+10 XP** por combatir.
8. **Contraataque** (doc 012): si la víctima **sobrevivió**, el golpe **no era ya
   un contraataque** y la distancia entre ambos es **1**, se encola con
   `commands.queue` un `EventoAtaque` invertido con `es_contraataque: true` (🔄) —
   lo lee el cursor en el **fotograma siguiente**, así que la bandera corta
   cualquier tercer golpe.

Las trazas ⚔️/⛰️ de los bonos están a nivel `trace` a propósito (visibles solo
con `RUST_LOG = "hex_tactics=trace"`).

## `gestionar_bajas` (`:290`)

Consume `EventoUnidadEliminada` y despawna a la víctima con `commands` (aplicado
en `ApplyDeferred`). Separado a propósito: otros consumidores del mensaje
(contadores, IA futura) pueden leerlo sin enterarse del despawn. En el mismo
fotograma, `limpiar_cola_iniciativa` (registrado **antes** que `gestionar_bajas`,
doc 011, plan 049) retira a la víctima de `ColaIniciativa` y reajusta
`indice_actual`, así que nadie se queda con el «turno fantasma» de un cadáver.

## Qué falta (diseñado, no implementado)

El contraataque (doc 012) **ya está**: vive dentro de `procesar_combate` con su
bandera `es_contraataque`, no como sistema propio — extraerlo a
`sistema_contraataques` queda como refactor eventual (`TODO.md`). El combate a
distancia está **a medio** (doc 013): la puerta (hoy con alcance efectivo) y los
anillos rojos del disco ya están (planes 056/057/063), pero la resolución del daño
no distingue el alcance del golpe y falta la proyección de línea. Los **bonos de
terreno y el clima** del doc 014 §2 **ya están** (plan 059: `procesar_combate`
consume `obtener_bono_defensa_terreno` y la lluvia ×0.80). Siguen pendientes:
subida de nivel con desbloqueo de rasgos (docs 017–018) y el generador de clima —
en `TODO.md` y marcados 📝 en el GDD.

## Verificación

35 tests en [la batería de combate](../tests/bateria-tests-combat-system.md):
rasgos (ventaja, simetría inversa, híbridos), altura, flanqueo (activación y
deduplicación de rasgos), suelo de daño, last-hit con XP y mensaje de muerte,
cursor del reader, el despawn de `gestionar_bajas`, el **bloque 5 del
contraataque** (doc 012, plan 054): llega en el update siguiente, no encadena un
segundo golpe, no hay respuesta a distancia 2 (inmunidad del arquero, GDD 03),
no flaquea, se descarta si su atacante muere y hereda la ventaja de rasgos; y el
**bloque 6 del clima y terreno** (doc 014 §2, planes 059–062): la lluvia muerde
solo al arco, el cuerpo a cuerpo pega entero y la cobertura del defensor entra en
su defensa (el flanqueo la anula).