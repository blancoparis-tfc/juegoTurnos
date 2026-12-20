# Batería de tests de `skill_system.rs`

> **Estado: ✅ implementada — 14 tests** en `skill_system::tests` (de 382 totales del crate). Cubren las cuatro puertas de activación de la tecla `H` y las dos ramas del rasgo: Flecha Perforante (daño puro + pipeline de muerte) y Vendaje de Campo (curación en área con tope). Números canónicos: [GDD 03 — Combate](../gdd/03-combate.md) («Habilidades especiales») y el paso [031](<../Parte2-motor-ia/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md>).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería del **doc 031** (habilidades especiales activas): fotografía el estado del módulo `skill_system.rs` — `procesar_habilidad_especial`, el único sistema que consume la tecla `H` — tras cerrarse la WIP del humano (plan 098): selección de objetivo por `(distancia, vida)` en vez de solo vida, muerte vía `EventoUnidadEliminada` con +50 XP de golpe de gracia, y registro en la tupla núcleo de `Update` de `main.rs` con `.after(procesar_combate)` + `.before` del pipeline de muerte (`gestionar_bajas`, `limpiar_cola_iniciativa`, `procesar_subida_nivel`).

![Andamiaje de la batería skill_system](bateria-tests/skill-andamiaje.svg)

*El andamiaje: las cuatro puertas en orden (una sola vez por pulsación, cola, activa viva y humana, ≥ 2 PA) y la bifurcación por rasgo; a la derecha, las piezas de test.*

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test skill_system::tests                          # toda la batería (14 tests)
cargo test skill_system::tests::flecha_letal_emite     # el test del pipeline de muerte
cargo test skill_system::tests::vendaje_cura          # el test del Vendaje con tope
```

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` + `StatesPlugin` (regla del repo: **nunca `DefaultPlugins`** en tests — abriría ventana y audio). El estado observable son **las propias entidades** (vida, PA, XP) y **los dos canales de mensajes** que escribe el sistema (`EventoTextoFlotante` y `EventoUnidadEliminada`), capturados con espías por `MessageReader` en el mismo fotograma. Seis piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_skill()` | `App::new()` + `MinimalPlugins` + `StatesPlugin` + `init_state::<EstadoPartida>()` + los dos `add_message` + `ButtonInput::default()` + `EntornoBatalla::default()` + `ColaIniciativa` + los dos espías, y la habilidad con `run_if(in_state(EnCombate))` + los espías `.after()` (espejo de `main.rs`) | Sin `add_message` los `MessageWriter` panicarían con «Message not initialized». El `run_if` replica la puerta del schedule real. App **nueva por test**: cero filtraciones de estado. |
| `app_integracion_muerte()` | igual pero con `habilidad → limpiar_cola_iniciativa → gestionar_bajas` encadenados (`.chain()`) | El test de integración necesita la cadena real de consumo de la muerte en el mismo fotograma, como en el `main.rs` (`.before`). Añade `EventoFinRondaGlobal` porque la purga a la última posición lo escribe. |
| `spawn_ficha(app, coord, ficha)` | Spawnea un combatiente con todo lo que leen el sistema y el pipeline: Unidad, PosicionHex, Estadisticas, PuntosAccion, PerfilCombate y Experiencia | La `Ficha` (struct con `Default`) trae bando, rasgo, vida, PA, daño y rango; cada test sobrescribe solo lo que le importa. Defensa base fija en 5 (la Flecha la ignora de todos modos). |
| `pulsar_h(app)` | `ButtonInput::press(KeyCode::KeyH)` sobre el recurso del mundo | Sin ventana no hay teclado real: mismo patrón que `game_systems::tests` y `battle_end_system::tests`. |
| `pa_de(app, ent)` / `vida_de(app, ent)` | Lecturas cortas de PA y vida | Las aserciones leen el mundo, no los espías: el contrato son los componentes. |
| MuertesCapturadas / FlotantesDetectadas | Dos espías (`MessageReader`) que guardan los mensajes completos (víctima/asesino y mensaje/hex/color) | Permiten afirmar **sobre el contenido** del aviso y de la muerte, no solo sobre la cantidad (patrón `MuertesDetectadas` de `combat_system`). |

**El matiz de `just_pressed`**: en un entorno headless **nada limpia** el estado «justo pulsado» (lo hace el pipeline de ventana de Bevy; por eso los tests del repo pulsano una sola vez). El test `la_h_pulsada_se_ejecuta_un_solo_fotograma` simula esa limpieza con `clear_just_pressed` entre `update()` y demuestra que sin pulsación nueva la habilidad no se repite.

## Los 14 tests, por bloque

### Bloque 1 — Puertas y activación (6 tests)

Las cuatro puertas del sistema más las dos garantías de schedule (una ejecución por pulsación y el `run_if` del `main.rs`).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_h_pulsada_se_ejecuta_un_solo_fotograma` | Tras pulsar H y un `update()`, el Vendaje cura una sola vez (55 → 80, un único VFX); con `clear_just_pressed` entre frames, el segundo `update()` no activa | `just_pressed` dura **un fotograma**: sin esta garantía, la habilidad se repetiría cada frame con la tecla «mantenida» y quemaría los PA en un parpadeo. Fija además el contrato de limpieza del input headless. | [skill-la_h_pulsada_se_ejecuta_un_solo_fotograma.svg](bateria-tests/skill-la_h_pulsada_se_ejecuta_un_solo_fotograma.svg) |
| `cola_vacia_h_no_ejecuta_nada` | Con `ColaIniciativa` vacía, la H no produce VFX ni gasta PA | Puerta 2: sin unidad activa no hay turno que servir. Índice fuera de rango garantizado: leer `orden_unidades[indice_actual]` sin esta guarda panificaría. | [skill-cola_vacia_h_no_ejecuta_nada.svg](bateria-tests/skill-cola_vacia_h_no_ejecuta_nada.svg) |
| `la_activa_fantasma_no_rompe` | Una entidad en la cola que la query no resuelve (solo `Unidad`, sin componentes de combate) hace que el `get()` falle y el sistema salga limpio | Puerta 3a (fantasma-seguro): una baja pendiente de despawn o una ficha incompleta no deben tumbar el frame. Mismo patrón que el panel de ficha de `ui_system`. | [skill-la_activa_fantasma_no_rompe.svg](bateria-tests/skill-la_activa_fantasma_no_rompe.svg) |
| `la_unidad_enemiga_activa_no_ejecuta_h` | Con un orco como unidad activa, la H no ejecuta nada y sus PA quedan intactos | Puerta 3b: la tecla pertenece al **jugador humano**; la IA ya tiene su propio consumo de PA (`ai_system`). Sin esta guarda, un orco «activo» por un bug de la cola gastaría PA en una habilidad que no le corresponde. | [skill-la_unidad_enemiga_activa_no_ejecuta_h.svg](bateria-tests/skill-la_unidad_enemiga_activa_no_ejecuta_h.svg) |
| `con_menos_de_2_pa_avisa_y_no_gasta` | Con 1 PA: un único VFX naranja «¡Sin PA suficientes!» sobre la activa, PA intactos y sin curación | Puerta 4, la única que **avisa**: mover dos casillas deja 0 PA y el jugador debe saber por qué la H «no responde». Si el aviso gastara PA o curara, la economía táctica se rompería en silencio. | [skill-con_menos_de_2_pa_avisa_y_no_gasta.svg](bateria-tests/skill-con_menos_de_2_pa_avisa_y_no_gasta.svg) |
| `fuera_de_en_combate_la_h_no_ejecuta` | Transicionando a `Victoria`, la H pulsada no cura ni genera VFX | La puerta `run_if(in_state(EnCombate))` del `main.rs`: el tablero muerto no escucha. Mismo contrato que la tienda bajo `run_if(Victoria)` (doc 029) — la habilidad es un sistema de juego y se congela con el resto. | [skill-fuera_de_en_combate_la_h_no_ejecuta.svg](bateria-tests/skill-fuera_de_en_combate_la_h_no_ejecuta.svg) |

![La H pulsada se ejecuta un solo fotograma](bateria-tests/skill-la_h_pulsada_se_ejecuta_un_solo_fotograma.svg)

*`la_h_pulsada_se_ejecuta_un_solo_fotograma`: fotograma 1 cura (55 → 80, un VFX); fotograma 2 con la tecla limpiada, nada.*

![Cola vacía: la H no ejecuta nada](bateria-tests/skill-cola_vacia_h_no_ejecuta_nada.svg)

*`cola_vacia_h_no_ejecuta_nada`: la cola vacía corta antes de tocar a nadie; los PA del héroe quedan en 2/2.*

![La activa fantasma no rompe el sistema](bateria-tests/skill-la_activa_fantasma_no_rompe.svg)

*`la_activa_fantasma_no_rompe`: el `get()` sobre la ficha sin componentes falla y el sistema sale limpio.*

![La unidad enemiga activa no ejecuta la H](bateria-tests/skill-la_unidad_enemiga_activa_no_ejecuta_h.svg)

*`la_unidad_enemiga_activa_no_ejecuta_h`: el orco activo no es el jugador: la H se ignora.*

![Con menos de 2 PA: aviso naranja y no gasta](bateria-tests/skill-con_menos_de_2_pa_avisa_y_no_gasta.svg)

*`con_menos_de_2_pa_avisa_y_no_gasta`: el único aviso del sistema, naranja sobre la activa, sin gastar PA ni curar.*

![Fuera de EnCombate la H está congelada](bateria-tests/skill-fuera_de_en_combate_la_h_no_ejecuta.svg)

*`fuera_de_en_combate_la_h_no_ejecuta`: en `Victoria` el `run_if` congela la tecla; el héroe sigue en 55/100.*

### Bloque 2 — Flecha Perforante (rama Distancia, 6 tests)

La rama ofensiva: coste, daño puro, selección de objetivo, las dos guardas de «sin gasto» y el pipeline de muerte completo.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `flecha_gasta_2_pa_y_hace_dano_puro_ignorando_defensa` | Arquero (dmg 15, rng 2) contra orco de 50 PV: gasta 2 PA y le quita 27 (50 → 23); la defensa 5 del orco se ignora por completo | Fija los números del GDD 03 (+12 perforante) y la promesa de la habilidad: daño **puro** — ni defensa, ni terreno, ni armadura. Con defensa restaría 22; si alguien «arregla» la fórmula, este test salta. | [skill-flecha_gasta_2_pa_y_hace_dano_puro_ignorando_defensa.svg](bateria-tests/skill-flecha_gasta_2_pa_y_hace_dano_puro_ignorando_defensa.svg) |
| `flecha_elige_al_enemigo_mas_cercano` | Entre un enemigo a distancia 1 (40 PV) y uno a distancia 2 (10 PV), la flecha va al **cercano** (40 → 13); el lejano queda intacto | Fija la corrección del bug de la WIP, que comparaba **solo la vida** y elegiría al lejano de 10 PV. El GDD 03 pide «el enemigo vivo **más cercano** dentro del rango efectivo»; la comparación es por la tupla `(distancia, vida)`. | [skill-flecha_elige_al_enemigo_mas_cercano.svg](bateria-tests/skill-flecha_elige_al_enemigo_mas_cercano.svg) |
| `flecha_a_distancia_igual_prefiere_menos_vida` | A distancia igual (los dos a d=1), golpea al de 30 PV (30 → 3), no al sanote de 40 | El desempate de la tupla: a igualdad de cercanía, **rematar** (menos vida) antes que abrir hueco. Es el mismo criterio que la IA (`ai_system`: «prefiere el objetivo de menos vida») — las dos ramas del juego deben pensar igual. | [skill-flecha_a_distancia_igual_prefiere_menos_vida.svg](bateria-tests/skill-flecha_a_distancia_igual_prefiere_menos_vida.svg) |
| `flecha_sin_enemigo_a_tiro_avisa_y_no_gasta` | Sin enemigo vivo dentro del rango efectivo: aviso naranja «Sin objetivo a tiro» y PA intactos | La segunda puerta de «no gasto»: la habilidad se cancela **antes** de descontar PA. Sin esto, disparar al vacío quemaría 2 PA por nada — el jugador castigaría al sistema en vez de a su posicionamiento. | [skill-flecha_sin_enemigo_a_tiro_avisa_y_no_gasta.svg](bateria-tests/skill-flecha_sin_enemigo_a_tiro_avisa_y_no_gasta.svg) |
| `flecha_letal_emite_muerte_y_da_50_xp` | Daño letal (20 − 27 → 0): la vida queda a 0, la activa suma **+50 XP** y sale un `EventoUnidadEliminada { victima: orco, asesino: arquero }` | El corazón del fix de la WIP: la habilidad escribe la vida en directo, así que el pipeline de muerte hay que dispararlo **a mano**. Sin el mensaje, un enemigo a 0 PV seguiría contando como viva para `verificar_fin_batalla` y bloquearía la victoria (zombi de 0 PV). El +50 es el golpe de gracia del GDD 03 §Experiencia (sin el +10 base: la habilidad no es un golpe de `procesar_combate`). | [skill-flecha_letal_emite_muerte_y_da_50_xp.svg](bateria-tests/skill-flecha_letal_emite_muerte_y_da_50_xp.svg) |
| `flecha_letal_despawna_y_purga_la_cola` | Integración con `habilidad → limpiar_cola → gestionar_bajas` encadenados: el orco abatido **despawnea** y sale de la cola en el mismo fotograma (cola final: `[arquero]`) | Demuestra que el `.before` del `main.rs` funciona: la muerte se consume en el frame en que nace, sin zombis. Si alguien reordena el schedule (o la habilidad vuelve a la tupla de la derecha), la purga y el despawn se desincronizan y este test lo detecta. | [skill-flecha_letal_despawna_y_purga_la_cola.svg](bateria-tests/skill-flecha_letal_despawna_y_purga_la_cola.svg) |

![Flecha: 2 PA y daño puro que ignora la defensa](bateria-tests/skill-flecha_gasta_2_pa_y_hace_dano_puro_ignorando_defensa.svg)

*`flecha_gasta_2_pa_y_hace_dano_puro_ignorando_defensa`: 15 + 12 = 27 puros; el orco pasa de 50 a 23 y el arquero se queda a 0 PA.*

![Flecha: el enemigo más cercano recibe la flecha](bateria-tests/skill-flecha_elige_al_enemigo_mas_cercano.svg)

*`flecha_elige_al_enemigo_mas_cercano`: d=1 golpeado (40 → 13) aunque el lejano tenga menos vida (10 PV intacto).*

![Flecha: a distancia igual, el de menos vida](bateria-tests/skill-flecha_a_distancia_igual_prefiere_menos_vida.svg)

*`flecha_a_distancia_igual_prefiere_menos_vida`: empate d=1 → remata al de 30 PV (30 → 3); el sanote de 40 queda intacto.*

![Flecha sin objetivo a tiro: aviso y no gasta](bateria-tests/skill-flecha_sin_enemigo_a_tiro_avisa_y_no_gasta.svg)

*`flecha_sin_enemigo_a_tiro_avisa_y_no_gasta`: nadie dentro del rango efectivo → aviso naranja y PA intactos.*

![Flecha letal: mensaje de muerte y +50 XP](bateria-tests/skill-flecha_letal_emite_muerte_y_da_50_xp.svg)

*`flecha_letal_emite_muerte_y_da_50_xp`: el orco a 0 PV, +50 XP al arquero y el `EventoUnidadEliminada` en el correo.*

![Integración: despawn y purga en el mismo fotograma](bateria-tests/skill-flecha_letal_despawna_y_purga_la_cola.svg)

*`flecha_letal_despawna_y_purga_la_cola`: la cadena del `main.rs` en un frame — flecha, purga de cola y despawn.*

### Bloque 3 — Vendaje de Campo (rama Infantería, 2 tests)

La rama de curación en área: a quién cura (y con qué tope) y a quién **no** cura.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `vendaje_cura_a_si_misma_y_a_adyacentes_con_tope` | El héroe activo (55/100) se cura a 80 y el soldado adyacente (40/60) a 60 —tope en su vida máxima—; gasta 2 PA y emite **dos** VFX verdes («+25 PV» y «+20 PV», lo que cada una recuperó de verdad) | Fija el radio (distancia ≤ 1, incluida la propia activa) y el tope por unidad. El VFX muestra lo **recuperado**, no la curación nominal: un soldado a 59/60 vería «+1 PV», no «+25» — el aviso tiene que ser honesto. | [skill-vendaje_cura_a_si_misma_y_a_adyacentes_con_tope.svg](bateria-tests/skill-vendaje_cura_a_si_misma_y_a_adyacentes_con_tope.svg) |
| `vendaje_respeta_bando_tope_y_distancia` | No cura al enemigo adyacente, ni al aliado a distancia 2, ni «cura» a quien ya está al tope (cero VFX fantasma) — y aun así consume los 2 PA | Las tres guardas de la rama B en un solo test: bando, radio y tope. El VFX solo nace cuando alguien **recupera algo** (sin parpadeos fantasma sobre sanos), pero la habilidad se gasta igual: el coste lo decide el jugador al pulsar, no el estado del anillo. | [skill-vendaje_respeta_bando_tope_y_distancia.svg](bateria-tests/skill-vendaje_respeta_bando_tope_y_distancia.svg) |

![Vendaje: cura a sí misma y a adyacentes, con tope](bateria-tests/skill-vendaje_cura_a_si_misma_y_a_adyacentes_con_tope.svg)

*`vendaje_cura_a_si_misma_y_a_adyacentes_con_tope`: héroe 55 → 80 y soldado 40 → 60 (topado), dos VFX verdes en el anillo d ≤ 1.*

![Vendaje: bando, tope y radio se respetan](bateria-tests/skill-vendaje_respeta_bando_tope_y_distancia.svg)

*`vendaje_respeta_bando_tope_y_distancia`: enemigo, sobre-sanos y lejanos intactos; los PA se consumen igual.*

## Qué NO cubre todavía

- **Teclado real**: los tests usan `ButtonInput::press()` sobre el recurso (sin ventana); el pipeline de ventana de Bevy —el que limpia `just_pressed` cada frame— se ejercita en la partida, no aquí.
- **Píxeles**: los VFX se verifican como **mensajes** `EventoTextoFlotante` (texto, hex y color), no como `Text2d` dibujado; la capa visual es del doc 025 y su propia batería.
- **La subida de nivel por los +50 XP**: aquí se fija que la XP se **otorga**; su conversión en nivel (`procesar_subida_nivel`, umbral `100 × (nivel+1)`) tiene batería propia en `combat_system`/`main`. El `.before(procesar_subida_nivel)` del schedule garantiza el mismo fotograma, pero no se testea en este módulo.
- **Interacción con la tienda y la campaña**: la habilidad no paga oro ni cura veteranos guardados; eso vive en `shop_system`/`save_system`/`battle_end_system`.
- **La niebla de guerra y el clima sobre la Flecha**: el daño perforante ignora defensa y terreno **por diseño** (GDD 03); el rango efectivo sí lo modula `EntornoBatalla` (Noche recorta), pero los tests usan el entorno por defecto (Día).

## Relación con el resto

- [GDD 03 — Combate](../gdd/03-combate.md): contrato de diseño de las habilidades (2 PA, +12 perforante, +25 vendaje, +50 XP de golpe de gracia).
- [Doc 031](<../Parte2-motor-ia/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md>): la guía paso a paso de la que sale este módulo (su WIP se cerró en el plan 098).
- [Batería de combate](bateria-tests-combat-system.md): el pipeline de muerte que la Flecha dispara a mano (`EventoUnidadEliminada`, `gestionar_bajas`) y el reparto de XP del last-hit.
- [Batería de `game_systems`](bateria-tests-game-systems.md): `limpiar_cola_iniciativa`, el purgador de la cola que la integración testea encadenado.
- [Batería de `vfx_system`](bateria-tests-vfx-system.md): el canal `EventoTextoFlotante` por el que viajan los avisos (naranja «sin PA», cian «perforante», verde «+X PV»).
- [Batería de `battle_end_system`](bateria-tests-battle-end-system.md): `EstadoPartida` y el patrón `run_if` que la puerta 6 replica; `verificar_fin_batalla` es quien bloquearía la victoria con un zombi de 0 PV.
- Conceptos: [habilidades-especiales](../conceptos/sistema_combate/habilidades-especiales.md) y [unidad-activa](../conceptos/turnos/unidad-activa.md) — la teoría que este módulo implementa.