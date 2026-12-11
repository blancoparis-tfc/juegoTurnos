# Batería de tests de `environment_system.rs`

> **Estado: ✅ implementada — 17 tests** en `environment_system::tests` (de 170 totales del crate). Cubren el estado inicial del recurso, el alcance efectivo por noche/niebla/lluvia, el multiplicador de daño a distancia, el bono plano de defensa por terreno y el sistema del ciclo día/noche disparado por `EventoFinRondaGlobal`. Números canónicos: [GDD 06 — Entorno](../gdd/06-entorno.md) y, para la casa, [GDD 01 — Tablero](../gdd/01-tablero-y-mundo.md) / [GDD 12 — Futuro](../gdd/12-futuro.md).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería del **sistema ambiental del doc 014** ([`014-bono-terreno-ciclo-dia-noche-clima.md`](../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md)): fotografía el estado de `EntornoBatalla` (ronda, momento del día y clima) y las tres reglas que lo leen — alcance efectivo, multiplicador de daño a distancia y bono de defensa por terreno. **WIP sin commitear**: el módulo existe y se testea de forma aislada. Desde el plan 060 el recurso `EntornoBatalla` **sí se inicializa** en `main.rs` y `procesar_combate` lo lee (lluvia ×0.80 y bono de terreno, bloque 6 de la batería de combate); el sistema `actualizar_entorno_ronda` sigue **sin registrarse** — el ciclo día/noche aún no corre en la partida real (ver «Qué NO cubre todavía»).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test environment_system::tests              # toda la batería
cargo test environment_system::tests::la_noche    # los 3 del ciclo/noche que empiezan así
cargo test environment_system::tests::nombre      # un test concreto
```

## El andamiaje: qué es y por qué existe

Los tests del bloque 5 montan un `World` aislado con `MinimalPlugins` (regla del repo: **nunca `DefaultPlugins`** en tests — abriría ventana y audio). A diferencia de la batería de `game_systems`, **no hacen falta espías ni gatillos**: el propio recurso `EntornoBatalla` es el estado observable del avance ambiental, y los eventos se encojen con `write_message` directo (mismo patrón que la economía de fin de ronda). Tres piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_entorno()` | `App::new()` + `MinimalPlugins` + `init_resource::<EntornoBatalla>()` + `add_message::<EventoFinRondaGlobal>()` + `add_systems(Update, actualizar_entorno_ronda)` | Sin `init_resource` el `ResMut` fallaría la validación; sin `add_message` el `MessageReader` panicaría con «Message not initialized». App **nueva por test**: cero filtraciones de estado. |
| `enviar_fin_de_ronda(app, n)` | Encola `n` `EventoFinRondaGlobal` en el correo; el próximo `app.update()` los consume | El mismo patrón `write_message` de la batería de `game_systems`: el evento nace antes del frame que lo procesa. `n = 2/3/6` ejercita el bucle `read()` y los disparos de alternancia. |
| `entorno_con(momento, clima)` | Construye un `EntornoBatalla` a mano con `ronda_actual: 1` | Los bloques 2 y 3 prueban **métodos puros** (sin App): basta el recurso en memoria con el clima/momento que interesa. |

## Los 17 tests, por bloque

### Bloque 1 — Estado inicial (`EntornoBatalla::default`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_entorno_por_defecto_empieza_en_ronda_1_dia_despejado` | El `Default` arranca en ronda 1 · Día · Despejado | Es el estado inicial que fijó el GDD 06 y el que asume `main.rs` al montar la partida; si el `Default` cambiara, la noche caería en otra ronda y el diseño del ciclo se rompería en silencio. | [entorno-el_entorno_por_defecto_empieza_en_ronda_1_dia_despejado.svg](bateria-tests/entorno-el_entorno_por_defecto_empieza_en_ronda_1_dia_despejado.svg) |

### Bloque 2 — Alcance efectivo (`calcular_rango_efectivo`)

Cinco combinaciones de momento/clima contra el mismo arquero (rango base 2). El anillo verde marca el alcance efectivo; el gris discontinuo, el rango base que se pierde.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `arquero_de_dia_despejado_dispara_a_su_rango_completo` | Día + Despejado: 2→2 y 3→3 | Contrato base: sin noche ni niebla no hay recorte; si una condición de más entrara, los arqueros perderían alcance a quemarropa. | [entorno-arquero_de_dia_despejado_dispara_a_su_rango_completo.svg](bateria-tests/entorno-arquero_de_dia_despejado_dispara_a_su_rango_completo.svg) |
| `la_noche_recorta_al_arquero_a_un_hexagono` | Noche: 2→1 | El efecto estrella del GDD 06: de noche la visibilidad cae y los arqueros solo disparan a 1 casilla. Lo lee la validación de alcance del CASO A (`sistema_movimiento_tactico`, bloque 9 de la batería de `game_systems`, doc 014 §3) y, desde el plan 063, también los anillos rojos (mitad visual cableada: bloque 4.d de la batería de `render_system`). | [entorno-la_noche_recorta_al_arquero_a_un_hexagono.svg](bateria-tests/entorno-la_noche_recorta_al_arquero_a_un_hexagono.svg) |
| `la_niebla_recorta_al_arquero_a_un_hexagono` | Niebla (de día): 2→1 | La niebla aplica el mismo recorte que la noche; sin este test, `Niebla` podría quedarse sin efecto y el clima dejaría de morder. | [entorno-la_niebla_recorta_al_arquero_a_un_hexagono.svg](bateria-tests/entorno-la_niebla_recorta_al_arquero_a_un_hexagono.svg) |
| `la_lluvia_no_reduce_el_alcance` | Lluvia (de día): 2→2 | Separa los dos modificadores del clima: la lluvia resta daño (bloque 3), **no** visión. Si alguien uniera las dos ramas del `if`, la lluvia recortaría alcance sin decirlo en el GDD. | [entorno-la_lluvia_no_reduce_el_alcance.svg](bateria-tests/entorno-la_lluvia_no_reduce_el_alcance.svg) |
| `cuerpo_a_cuerpo_mide_siempre_un_hexagono` | Guarda `rango_base <= 1`: 1→1 incluso con Noche + Niebla | El melee nunca debe «recortarse» a menos de 1 ni depender del clima; la primera rama del método lo blindaja. | [entorno-cuerpo_a_cuerpo_mide_siempre_un_hexagono.svg](bateria-tests/entorno-cuerpo_a_cuerpo_mide_siempre_un_hexagono.svg) |

### Bloque 3 — Multiplicador de daño a distancia (`multiplicador_dano_distancia`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `despejado_no_modifica_el_dano_a_distancia` | Despejado: x1.00 | El multiplicador neutro: sin clima, el daño de las unidades `Distancia` entra entero en `procesar_combate`. | [entorno-despejado_no_modifica_el_dano_a_distancia.svg](bateria-tests/entorno-despejado_no_modifica_el_dano_a_distancia.svg) |
| `la_lluvia_resta_un_veinte_por_ciento_al_dano` | Lluvia: x0.80 | El −20 % del GDD 06 (cuerdas de arco mojadas y viento); es el único clima que toca el daño. | [entorno-la_lluvia_resta_un_veinte_por_ciento_al_dano.svg](bateria-tests/entorno-la_lluvia_resta_un_veinte_por_ciento_al_dano.svg) |
| `la_niebla_no_toca_el_dano_a_distancia` | Niebla: x1.00 | Cierra la matriz clima×efecto: la niebla recorta alcance (bloque 2) pero no resta daño. | [entorno-la_niebla_no_toca_el_dano_a_distancia.svg](bateria-tests/entorno-la_niebla_no_toca_el_dano_a_distancia.svg) |

### Bloque 4 — Bono de defensa por terreno (`obtener_bono_defensa_terreno`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `los_bonos_de_terreno_siguen_la_tabla_del_gdd` | Llanura 0 · Bosque +5 · Montaña +8 · Agua −3 | Los números canónicos del GDD 06: la cobertura del defensor entra en `defensa_efectiva` del combate (doc 014 §2) y el flanqueo la anula. | [entorno-los_bonos_de_terreno_siguen_la_tabla_del_gdd.svg](bateria-tests/entorno-los_bonos_de_terreno_siguen_la_tabla_del_gdd.svg) |
| `la_casa_no_otorga_bono_plano_de_defensa` | Casa → 0 | **Ojo: `Casa = 0` no es cifra del GDD.** El GDD 01 solo da a la casa renta (10 oro/ronda); la idea «+20 % de defensa a la Infantería Ligera guarnecida» es concepto futuro (GDD 12) y la auditoría del diseño original la marcó como arista abandonada (B6). Este test fotografía el estado actual del código: si alguien implementa el +20 % (o cambia el 0), este test salta y obliga a actualizar el GDD antes que el código. | [entorno-la_casa_no_otorga_bono_plano_de_defensa.svg](bateria-tests/entorno-la_casa_no_otorga_bono_plano_de_defensa.svg) |

### Bloque 5 — Ciclo día/noche (`actualizar_entorno_ronda`)

El sistema avanza la ronda por cada `EventoFinRondaGlobal` y alterna Día/Noche cuando `(ronda − 1) % 3 == 0`. El clima **no lo toca**: ningún sistema activa aún Lluvia/Niebla (GDD 06).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `sin_fin_de_ronda_el_entorno_no_avanza` | `update()` sin eventos: ronda 1 · Día intactos | Contrato negativo: el bucle `read()` no itera sobre un correo vacío; sin esto, la ronda podría avanzar sola. | [entorno-sin_fin_de_ronda_el_entorno_no_avanza.svg](bateria-tests/entorno-sin_fin_de_ronda_el_entorno_no_avanza.svg) |
| `un_fin_de_ronda_avanza_sin_alternar_momento` | 1 evento: ronda 2, sigue de día | Fija que la ronda avanza **por evento** pero el momento solo cambia en el disparo `(ronda − 1) % 3 == 0`; la ronda 2 no debe caer en la noche. | [entorno-un_fin_de_ronda_avanza_sin_alternar_momento.svg](bateria-tests/entorno-un_fin_de_ronda_avanza_sin_alternar_momento.svg) |
| `la_noche_cae_en_la_ronda_4` | 3 eventos: ronda 4 · Noche, clima Despejado | El número canónico del GDD 06 («cae la Noche en la Ronda 4») y de paso fija que el ciclo no toca el clima. | [entorno-la_noche_cae_en_la_ronda_4.svg](bateria-tests/entorno-la_noche_cae_en_la_ronda_4.svg) |
| `el_alba_vuelve_en_la_ronda_7` | 6 eventos: ronda 7 · Día | La otra mitad del ciclo («amanece en la Ronda 7»): la alternancia es bidireccional, no un billete de ida. | [entorno-el_alba_vuelve_en_la_ronda_7.svg](bateria-tests/entorno-el_alba_vuelve_en_la_ronda_7.svg) |
| `varios_fin_de_ronda_en_un_frame_avanzan_varias_rondas` | Ronda 3 + 2 eventos en un frame: ronda 5 · Noche | Ejercita el bucle `for evento in read()`: ambos eventos cuentan y solo el primero cruza el límite (no se alternan de vuelta en el mismo frame). Pareja del `varios_fin_de_ronda_en_un_frame_cobran_varias_rondas` de `game_systems`. | [entorno-varios_fin_de_ronda_en_un_frame_avanzan_varias_rondas.svg](bateria-tests/entorno-varios_fin_de_ronda_en_un_frame_avanzan_varias_rondas.svg) |
| `el_cursor_del_reader_no_repite_el_avance` | Tras procesar 1 evento, un 2.º `update()` sin nuevos no avanza | El cursor del `MessageReader` avanza entre frames: sin este contrato, cada cierre de ronda se consumiría **una vez por frame para siempre** y la noche caería sola. | [entorno-el_cursor_del_reader_no_repite_el_avance.svg](bateria-tests/entorno-el_cursor_del_reader_no_repite_el_avance.svg) |

## Qué NO cubre todavía

- **El ciclo día/noche ya corre en la partida real** (deuda del plan 059 **pagada**, plan 062): `actualizar_entorno_ronda` se registra en el `Update` de `main.rs` (cierra la lista, tras `gestionar_avance_turno` — consume en el mismo frame los `EventoFinRondaGlobal` que emite la purga). La ronda y el momento avanzan en el juego: noche en la ronda 4, alba en la 7. El recurso ya se inicializaba en `main.rs` (plan 060) y `procesar_combate` lo lee. Siguen pendientes: el generador de Lluvia/Niebla (bala siguiente); la mitad visual del alcance en los anillos rojos ya está cableada (plan 063, bloque 4.d de la batería de `render_system`).
- **Nadie activa Lluvia/Niebla**: el GDD 06 lo dice explícitamente («ningún sistema activa Lluvia/Niebla todavía»); los tests fijan el clima a mano con `entorno_con` (y el bloque 9 de `game_systems` con `fijar_entorno`). Los lectores ya son reales — el combate (lluvia ×0.80, bloque 6 de su batería) y el sistema táctico (niebla/noche recortan alcance, bloque 9 de su batería) — pero falta el **generador**. Queda 📝 decidir el disparador (aleatorio por semilla o patrón por rondas).
- **El coste 3 PA del Bosque con lluvia** (GDD 06 / doc 07) es de **movimiento**, no de este módulo.
- **La elevación** (`Elevacion`, +15 % al que ataca desde arriba) vive en `combat_system.rs`, no aquí.

## Relación con el resto

- [GDD 06 — Entorno](../gdd/06-entorno.md): contrato de diseño (ciclo cada 3 rondas, noche en la 4, alba en la 7, lluvia ×0.80, tabla de terrenos).
- Doc 014: la guía paso a paso de la que sale este módulo (WIP).
- [Batería de `game_systems`](bateria-tests-game-systems.md): de donde viene `EventoFinRondaGlobal` (el disparador real de este sistema) y el patrón de espía/gatillo que aquí se simplifica. Su **bloque 9** (plan 061) es la consumidora del alcance efectivo: `sistema_movimiento_tactico` pasa el `rango_ataque` del perfil por `calcular_rango_efectivo` antes de comparar la distancia del CASO A.
- [Batería de `render_system`](bateria-tests-render-system.md): su **bloque 4.d** (planes 062/063) es la cara visual del entorno en el tablero — la guarda de `actualizar_indicadores_rango` reacciona al cambio de `EntornoBatalla` y reconstruye los anillos; desde el 063 el disco rojo también lee el alcance efectivo (mitad visual del doc 014 §3 cableada).
- [Batería de `combat_system`](bateria-tests-combat-system.md): **consumidora real** del bono de terreno y del multiplicador de lluvia (doc 014 §2, bloque 6 — plan 060): ahí se testea que `procesar_combate` consulta `obtener_bono_defensa_terreno` y `multiplicador_dano_distancia`.