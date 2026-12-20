# 04 — Combate

`src/combat_system.rs` implementa la resolución de ataques: triángulo de rasgos
(4, con la arista ampliada `Anticaballeria`), bono de altura, flanqueo colectivo,
suelo de daño, reparto de XP, **subida de nivel con desbloqueo de rasgos** y
bajas. Está **montado en el `App`, testado (55 tests) y conectado al juego real**:
desde el plan 044 el clic sobre un enemigo hace que `sistema_movimiento_tactico`
emita `EventoAtaque` — desde el 056 (doc 013) también a distancia 2+ mientras quepa
en el **alcance efectivo** (de noche o con Niebla el arquero recorta a 1, doc 014
§3) — y desde el 054 (doc 012) la víctima supervivente a distancia 1
**contraataca**; desde el 046 la cadena completa ocurre en la app real — el orco
de la oleada del doc 030 (85 HP, nivel 1) muere en 5 golpes del héroe (19 de daño
por golpe sobre el mapa procedural del plan 078) y `gestionar_bajas` borra su
ficha (verificado en ejecución y cubierto end-to-end por
`el_orco_de_la_oleada_muere_en_cinco_golpes`, plan 047 readaptado en 078 y 094).
Desde el 067 la XP acumulada **sube niveles** en el mismo fotograma del golpe
(`procesar_subida_nivel`, GDD 04) y desde el 068 los hitos de nivel **desbloquean
rasgos** (doc 018). Las reglas canónicas viven en [GDD 03](../gdd/readme.md) y la
teoría en [`doc/conceptos/sistema_combate/`](../conceptos/sistema_combate/readme.md).

![Pipeline de resolución de un ataque](assets/04-combate/pipeline-resolucion.svg)

## Piezas implementadas

| Pieza | Línea | Qué es |
|---|---|---|
| `RasgoCombate` | `:19` | enum `Copy` de 1 byte con **4** variantes: `InfanteriaLigera`, `Distancia`, `Cabelleria` y `Anticaballeria` (`:23`, arista del 018, plan 068) |
| `PerfilCombate` | `:30` | `dano_base`, `defensa_base`, `rasgos: Vec<RasgoCombate>` (híbridos), `bando_jugador` y `rango_ataque` (doc 013) — lo mutable (`dano_base`, `defensa_base`, `rasgos`) lo crecen la subida de nivel y el desbloqueo |
| `Experiencia` | `:41` | `xp_actual` + `nivel` (con `Default`; umbral `100·(nivel+1)` en `xp_para_siguiente_nivel`) |
| `Elevacion` | `:50` | `Llanura=0`, `Colina=1`, `Montana=2` con `nivel()` (`:60`) |
| `EventoAtaque` | `:79` | `{ atacante, defensor, es_contraataque }` — desacopla la decisión de ataque de su cálculo; la bandera evita cadenas infinitas de respuesta (doc 012) |
| `EventoUnidadEliminada` | `:89` | `{ victima, asesino }` — lo emite `procesar_combate` al matar |
| `EventoSubidaNivel` | `:96` | `{ entidad, nuevo_nivel }` — lo emite `procesar_subida_nivel`; **sin lector de juego aún** (deuda 15 del mapa) |

## El pipeline de `procesar_combate` (`:111`)

Por cada `EventoAtaque` pendiente (cursor propio del `MessageReader`): si el
atacante o el defensor ya no existen (despawn el mismo fotograma, p. ej. por un
contraataque previo), el golpe se descarta con `let Ok(..) else continue`.

1. **Ventaja de rasgo** — `tiene_ventaja_rasgo` (`:274`): Infantería Ligera >
   Distancia > Caballería > Infantería Ligera, **más la arista ampliada
   `Anticaballeria` > `Caballeria`** (doc 018, plan 068). Basta un par con ventaja
   entre los rasgos de atacante y defensor (híbridos incluidos):
   **multiplicador +0.25**. Se aplica también al contraataque (lo hereda).
2. **Altura** — si `elev_atk.nivel() > elev_def.nivel()`: **+0.15** (GDD Sección 2).
3. **Lluvia** — si el atacante tiene rasgo `Distancia` y el clima es `Lluvia`: el
   multiplicador se **multiplica por ×0.80** (`multiplicador_dano_distancia`, doc 014
   §2: cuerdas de arco mojadas y viento); el melee y los demás climas no tocan nada.
4. **Penalización de contraataque** — si `evento.es_contraataque`: el
   multiplicador se **multiplica por ×0.75** (defenderse resta potencia, GDD 03).
5. **Flanqueo colectivo** — `verificar_flanqueo_colectivo` (`:294`): si algún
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
   `commands.queue` (`:259`) un `EventoAtaque` invertido con
   `es_contraataque: true` (🔄) — lo lee el cursor en el **fotograma siguiente**,
   así que la bandera corta cualquier tercer golpe.
9. **Vfx** (doc 025, plan 086): cada golpe emite `EventoTextoFlotante` con el
   `−X` rojo (más «¡FLANQUEO!» si hubo flanqueo) sobre la casilla del objetivo.

Las trazas ⚔️/⛰️ de los bonos están a nivel `trace` a propósito (visibles solo
con `RUST_LOG = "hex_tactics=trace"`).

## Subida de nivel y rasgos (`procesar_subida_nivel`, `:338`)

Lee `Changed<Experiencia>` (registrado con `.after(procesar_combate)` en `main.rs`,
para resolverse en el mismo fotograma del golpe que dio la XP, GDD 04) y, mientras
`xp_actual ≥ umbral`, resta el umbral y sube nivel en bucle (una unidad puede subir
dos de golpe). Mejoras permanentes: **héroe +15/+4/+2** (vida máx/daño/defensa) o
**regular +10/+3/+1**, más **+10 PV** de adrenalina (con tope en la vida máxima).
Emite el texto dorado «¡NIVEL n!» por `EventoTextoFlotante` y **`EventoSubidaNivel`**
(sin lector de juego aún — deuda 15).

`evaluar_desbloqueo_rasgos` (`:407`) aplica los hitos del doc 018: **nivel 2** —
Infantería Ligera aprende `Anticaballeria`, Distancia aprende `Cabelleria` (jinete
arquero) y Caballería aprende `InfanteriaLigera`; **nivel 4, solo héroes** — tercer
rasgo maestro `Cabelleria`.

## `gestionar_bajas` (`:324`)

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
distancia (doc 013) está **completo según el GDD**: puerta con alcance efectivo,
anillos rojos del disco y resolución. Los **bonos de terreno y el clima** del doc
014 §2 **ya están** (plan 059). Siguen pendientes: el **generador de clima** (nadie
escribe `ClimaActual` todavía, solo lo lee `actualizar_entorno_ronda`), las
**habilidades activas** (doc 031, tecla `H` — 📝 en el GDD) y un lector de
`EventoSubidaNivel` (deuda 15).

## Verificación

55 tests en [la batería de combate](../tests/bateria-tests-combat-system.md),
repartidos en 9 bloques: triángulo de rasgos como función pura (ventaja, simetría
inversa, híbridos y la **arista `Anticaballeria`→`Caballeria`** del 068 — bloque
1), flanqueo colectivo (activación y deduplicación de rasgos — bloque 2),
`procesar_combate` extremo a extremo (altura, suelo de daño, last-hit con XP y
mensaje de muerte, cursor del reader — bloque 3), el despawn de `gestionar_bajas`
(bloque 4), el **contraataque** (doc 012, plan 054 — bloque 5): llega en el update
siguiente, no encadena un segundo golpe, no hay respuesta a distancia 2 (inmunidad
del arquero, GDD 03), no flaquea, se descarta si su atacante muere y hereda la
ventaja de rasgos; el **entorno en combate** (doc 014 §2, planes 059–062 — bloque
6): la lluvia muerde solo al arco, el cuerpo a cuerpo pega entero y la cobertura
del defensor entra en su defensa (el flanqueo la anula); la **subida de nivel**
(doc 017 / GDD 04, plan 067 — bloque 7): umbral, mejoras de héroe y regular, bucle
multi-nivel y texto dorado; el **desbloqueo de rasgos** (doc 018 / GDD 04, plan 068
— bloque 8): hitos de nivel 2 y 4 por tipo de tropa; y los **textos flotantes
emitidos** (doc 025 / GDD 03, plan 086 — bloque 9): el `−X` rojo por golpe y el
«¡FLANQUEO!» añadido.