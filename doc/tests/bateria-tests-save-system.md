# Batería de tests de `save_system.rs` (persistencia de campaña)

> **Estado: ✅ implementada - 10 tests** en `save_system::tests` (de 180 totales del crate).
> Cubren el input F5/F9, el volcado de las tropas del bando jugador al archivo RON (nombres,
> tesorería, fatiga), la escritura legible en disco y la carga: ida y vuelta completa, los dos
> modos de fallo (archivo ausente / corrupto) y el contrato negativo (sin eventos, no se toca
> nada). Contrato de diseño: [GDD 04 - Progresión](../gdd/04-progresion.md) (archivo único
> `campana_guardada.ron`, F5/F9) y [GDD 08 - Victoria](../gdd/08-victoria.md) (guardado
> automático al ganar, F9 al perder).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la primera batería de la **persistencia de campaña** del doc 015
([`015-persistencia-camapaña-serde-ron.md`](../Parte1-Esqueleto/015-persistencia-camapaña-serde-ron.md)):
fotografía lo que hacen `detectar_input_guardado`, `sistema_guardar_campana` y
`sistema_cargar_campana` — los tres sistemas que ya están montados en el `Update` de `main.rs`
(juntos con el recurso `DatosCampana` y los mensajes `EventoGuardarCampana`/`EventoCargarCampana`).
La campaña es la consecuencia permanente de la partida: la XP, el oro y las heridas de los
veteranos viajan entre batallas (GDD, readme §2).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test save_system::tests                    # toda la batería
cargo test save_system::tests::f5                # los 2 del input que empiezan así
cargo test save_system::tests::nombre            # un test concreto
```

**Ojo**: varios tests escriben y borran `campana_guardad.ron` en la raíz del repo. El propio
andamiaje los serializa con un mutex global y limpia el archivo al empezar y al terminar (también
si un assert falla a mitad), así que se puede correr la batería entera sin basura detrás.

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` (regla del repo: **nunca
`DefaultPlugins`** en tests — abriría ventana y audio). Seis piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_persistencia()` | `App::new()` + `MinimalPlugins` + `init_resource::<DatosCampana>()` + `init_resource::<TesoreriaJugador>()` + los 2 `add_message` | Sin `init_resource` los `ResMut` fallarían la validación; sin `add_message` el `MessageReader` panicaría con «Message not initialized». App **nueva por test**: cero filtraciones de estado. |
| `spawn_tropa(app, es_heroe, bando_jugador)` | Entidad con los 4 componentes que lee `sistema_guardar_campana` (`Estadisticas` 40/50, `PerfilCombate` 12/5 rango 1 Infantería Ligera, `Experiencia` 30 XP nivel 1, `EconomiaUnidad`) más `Unidad` | Valores reconocibles para afirmar sobre ellos sin ambigüedad; `Experiencia` no es `Default` a propósito: fija XP 30 / nivel 1 y comprueba que sobreviven al disco. |
| `GuardadosDetectados` / `CargasDetectadas` | Recursos espía que cuentan los mensajes de cada tipo que llegan al correo | Mismo patrón que los contadores de las baterías de `game_systems` y `main`: los tests verifican espías, no logs (en `MinimalPlugins` no hay subscriber y los `info!`/`error!` se descartan). |
| `OrdenGuardar`/`gatillo_guardar` y `OrdenCargar`/`gatillo_cargar` | Recurso-orden + sistema que escribe su evento delante del sistema de persistencia y se elimina a sí mismo | Mismo patrón que `GolpePendiente`/`gatillo_golpe` en la batería de `main`: el evento no se repite en fotogramas siguientes y el consumidor lo ve en el mismo frame (cursor por sistema de `MessageReader`). |
| `pulsar(app, tecla)` | Inserta `ButtonInput::<KeyCode>::default()` y pulsa la tecla | Sin ventana no hay teclado real; mismo patrón que `espacio_emite_evento_fin_de_turno` en `game_systems`. |
| `GuardiánDisco` / `disco_aislado()` | Mutex global (`OnceLock<Mutex<()>>`) que los tests con disco adquieren al empezar; borra `RUTA_GUARDADO` antes y en su `Drop` | `cargo test` corre los tests **en paralelo** y la ruta de guardado es una `const` fija: sin serialización, dos tests se pisarían el archivo. El `Drop` limpia incluso cuando un assert falla. |

## Los 10 tests, por bloque

### Bloque 1 — Input F5/F9 (`detectar_input_guardado`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `f5_emite_evento_guardar_campana` | F5 pulsado → exactamente 1 `EventoGuardarCampana` y 0 cargas | El gatillo manual del guardado (GDD 04: «F5 = guardar»); si el mensaje dejara de viajar, `sistema_guardar_campana` se quedaría sordo y la campaña nunca se escribiría. | [save-f5_emite_evento_guardar_campana.svg](bateria-tests/save-f5_emite_evento_guardar_campana.svg) |
| `f9_emite_evento_cargar_campana` | F9 pulsado → exactamente 1 `EventoCargarCampana` y 0 guardados | El camino inverso (GDD 08: «F9 carga la última partida guardada» tras la derrota); fija que cada tecla dispara su propio mensaje y no toca el otro. | [save-f9_emite_evento_cargar_campana.svg](bateria-tests/save-f9_emite_evento_cargar_campana.svg) |
| `otra_tecla_no_emite_nada` | La A pulsada → 0 guardados y 0 cargas | Evita escrituras/lecturas de disco fantasma por teclas con otro uso en la partida; pareja del `otra_tecla_no_emite_fin_de_turno` de `game_systems`. | [save-otra_tecla_no_emite_nada.svg](bateria-tests/save-otra_tecla_no_emite_nada.svg) |

### Bloque 2 — Guardado (`sistema_guardar_campana`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `solo_guarda_unidades_del_bando_jugador` | Héroe + soldado del jugador entran en la reserva; el enemigo (`bando_jugador = false`) queda fuera | El filtro del doc 015 («extrae las unidades supervivientes **del jugador**»): la reserva es el banco de veteranos del jugador, no del mapa entero. Si el filtro desapareciera, la siguiente batalla desplegaría enemigos. | [save-solo_guarda_unidades_del_bando_jugador.svg](bateria-tests/save-solo_guarda_unidades_del_bando_jugador.svg) |
| `nombra_al_heroe_y_numera_los_veteranos` | El héroe se llama «Comandante (Héroe)»; los soldados, «Veterano #2» y «Veterano #3» | **Fija una particularidad del código actual**: el contador de veteranos avanza también con el héroe, así que la numeración empieza en #2. Es una fotografía, no una aprobación: si alguien lo corrige a #1, este test salta y obliga a decidir (el GDD 12 aún no cierra la nomenclatura de veteranía). | [save-nombra_al_heroe_y_numera_los_veteranos.svg](bateria-tests/save-nombra_al_heroe_y_numera_los_veteranos.svg) |
| `copia_la_tesoreria_y_asigna_fatiga` | Tesorería 120 → `oro_tesoreria = 120`; todos los veteranos con `fatiga = 1` | El oro de la campaña vive en dos sitios (recurso en memoria y archivo) y el guardado los sincroniza; la fatiga 1 es la regla del doc 015 («al terminar una batalla, ganan 1 punto de fatiga») que penaliza desplegar sin descansar. | [save-copia_la_tesoreria_y_asigna_fatiga.svg](bateria-tests/save-copia_la_tesoreria_y_asigna_fatiga.svg) |
| `escribe_el_archivo_ron_en_disco` | Tras guardar existe `campana_guardad.ron`, contiene `reserva_veteranos` y re-parsea como `DatosCampana` (oro 75, 1 veterano) | Contrato de formato del GDD 04: texto pretty legible con `ron::ser::to_string_pretty`. El test vuelve a leerlo con `ron::from_str` — exactamente lo que hará `sistema_cargar_campana` al pulsar F9. | [save-escribe_el_archivo_ron_en_disco.svg](bateria-tests/save-escribe_el_archivo_ron_en_disco.svg) |

### Bloque 3 — Carga (`sistema_cargar_campana`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `ida_y_vuelta_guardar_cargar_restaura_estado` | Guardar → destrozar el estado en memoria (oro 0, reserva vacía) → cargar: vuelven el oro (200), la reserva (2 veteranos) y la tesorería se sincroniza; el héroe conserva XP 30 / nivel 1 / fatiga 1 | El propósito entero del módulo: la campaña sobrevive al cierre del juego. Sin la ida y vuelta, el guardado sería decoración; este test es el que cae primero si alguien rompe la serialización (campos que no viajan, tesorería que no se re-sincroniza…). | [save-ida_y_vuelta_guardar_cargar_restaura_estado.svg](bateria-tests/save-ida_y_vuelta_guardar_cargar_restaura_estado.svg) |
| `archivo_corrupto_o_ausente_no_rompe_nada` | Sin archivo (primera partida) y con contenido basura («esto no es ron {[[[»): el sistema registra el error y deja `DatosCampana` y la tesorería intactos, sin panic | Los dos modos de fallo reales de un jugador: partida nueva (aún no hay `.ron`) y archivo corrupto (edición a mano o disco dañado). La partida debe seguir jugable en ambos casos — el error va por `tracing::error!`, no por pánico. | [save-archivo_corrupto_o_ausente_no_rompe_nada.svg](bateria-tests/save-archivo_corrupto_o_ausente_no_rompe_nada.svg) |
| `sin_eventos_no_toca_disco_ni_recursos` | `update()` con los dos sistemas registrados y el correo vacío: no se crea el archivo, la reserva y la tesorería siguen a cero | Contrato de responsabilidad (pareja del `la_escena_no_toca_tesoreria_ni_tablero` de `main`): los sistemas de persistencia solo actúan sobre mensaje. Sin esto, cada frame podría reescribir el disco o pisar la reserva. | [save-sin_eventos_no_toca_disco_ni_recursos.svg](bateria-tests/save-sin_eventos_no_toca_disco_ni_recursos.svg) |

## Qué NO cubre todavía

- **El guardado automático de la victoria y el F9 de la derrota** (GDD 08): nadie emite
  `EventoGuardarCampana` desde `gestionar_bajas`/condiciones de victoria todavía — el único
  disparador actual es la tecla F5. Tampoco existe el cartel «DERROTA TÁCTICA» que ofrece F9.
- **El despliegue de veteranos** (doc 016 / GDD 04): `reserva_veteranos` se guarda y se carga,
  pero **nadie la consume todavía** — al empezar una batalla no se spawnearan las unidades de la
  reserva (con su fatiga aplicada). La reserva es hoy un archivo de ida y vuelta sin uso de juego.
- **`nivel_mapa_actual`**: el recurso lo trae `Default` (0) y el guardado lo preserva tal cual,
  pero no hay sistemas que lo incrementen (la victoria del GDD 08 lo haría `+= 1`) ni que
  escalen enemigos con él (GDD 05).
- **La ruta del archivo**: el código usa la `const` `campana_guardad.ron` (raíz del repo),
  mientras el doc 015 y el GDD 04 escriben `campana_guardada.ron`. La discrepancia se deja
  apuntada (plan 065): renombrarla toca código de producción y la decisión está del lado del
  humano. Tampoco hay aún directorio de guardado configurable (p. ej. `%APPDATA%`).
- **Integración con la partida real**: los tests montan su propia App; no se prueba la cadena
  completa F5 → guardado → F9 → carga sobre las unidades de `configurar_escena` (los sistemas ya
  están registrados en `main.rs`, pero esa integración end-to-end sería batería de `main`).

## Relación con el resto

- [GDD 04 - Progresión](../gdd/04-progresion.md): contrato de diseño de la persistencia (archivo
  único `campana_guardada.ron`, pretty RON, F5/F9, veteranos entre batallas).
- [GDD 08 - Victoria](../gdd/08-victoria.md): guardado automático al ganar (`EventoGuardarCampana`)
  y F9 como salida de la derrota.
- Doc 015: la guía paso a paso de la que sale el módulo (ya implementado y montado en `main.rs`).
- [Batería de `main`](bateria-tests-main.md): de donde viene el patrón de gatillo
  (`GolpePendiente`) y el contrato negativo (`la_escena_no_toca_tesoreria_ni_tablero`); su
  pendiente «integración end-to-end de F5/F9 sobre la escena real» es la continuación natural.
- [Batería de `game_systems`](bateria-tests-game-systems.md): el patrón de teclado simulado con
  `ButtonInput` (`espacio_emite_evento_fin_de_turno`) que aquí se reutiliza para F5/F9.