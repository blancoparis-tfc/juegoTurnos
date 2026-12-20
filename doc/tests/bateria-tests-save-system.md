# Batería de tests de `save_system.rs` (persistencia de campaña)

> **Estado: ✅ implementada - 17 tests** en `save_system::tests` (de 368 totales del crate).
> Cubren el input F5/F9 (**con su bloqueo en `Victoria`**, doc 029), el volcado de las tropas del
> bando jugador al archivo RON (nombres, tesorería, fatiga), la escritura legible en disco, la
> carga (ida y vuelta completa, los dos modos de fallo y el contrato negativo), el despliegue de
> la reserva al empezar la batalla (escuadra base, carga del `.ron`, fatiga, desbaje de las
> **cinco** zonas y archivo corrupto — el despliegue **consume** la reserva, doc 029/plan 093;
> desde el plan 094 el mismo sistema spawna además **la oleada del doc 030** antes de desplegar)
> **y la regresión del núcleo solo-memoria de la cadena de victoria** (doc 028, plan 092:
> `desplegar_reserva_en_tablero` prioriza la reserva en memoria sobre el `.ron`). Contrato de
> diseño: [GDD 04 - Progresión](../gdd/04-progresion.md) (archivo único `campana_guardada.ron`,
> F5/F9) y [GDD 08 - Victoria](../gdd/08-victoria.md) (guardado automático al ganar, F9 al perder).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería de la **persistencia de campaña** del doc 015
([`015-persistencia-camapaña-serde-ron.md`](../Parte1-Esqueleto/015-persistencia-camapaña-serde-ron.md))
y del despliegue de veteranos del doc 016: fotografía lo que hacen `detectar_input_guardado`,
`sistema_guardar_campana`, `sistema_cargar_campana` (montados en el `Update` de `main.rs`) y
`desplegar_desde_reserva` (montado en el `Startup`; desde el plan 094 vive en `game_systems.rs`,
donde spawna la oleada del doc 030 antes de desplegar), más su núcleo solo-memoria
`desplegar_reserva_en_tablero` (la cadena `OnExit(Victoria)` del doc 028 lo usa para no pisar la
reserva descansada con el `.ron` viejo). La campaña es la consecuencia permanente de la
partida: la XP, el oro y las heridas de los veteranos viajan entre batallas (GDD, readme §2), y la
reserva se materializa en el tablero al empezar cada una.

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
`DefaultPlugins`** en tests — abriría ventana y audio). Diez piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_persistencia()` | `App::new()` + `MinimalPlugins` + `init_resource::<DatosCampana>()` + `init_resource::<TesoreriaJugador>()` + los 2 `add_message` | Sin `init_resource` los `ResMut` fallarían la validación; sin `add_message` el `MessageReader` panicaría con «Message not initialized». App **nueva por test**: cero filtraciones de estado. |
| `spawn_tropa(app, es_heroe, bando_jugador)` | Entidad con los 4 componentes que lee `sistema_guardar_campana` (`Estadisticas` 40/50, `PerfilCombate` 12/5 rango 1 Infantería Ligera, `Experiencia` 30 XP nivel 1, `EconomiaUnidad`) más `Unidad` | Valores reconocibles para afirmar sobre ellos sin ambigüedad; `Experiencia` no es `Default` a propósito: fija XP 30 / nivel 1 y comprueba que sobreviven al disco. |
| `GuardadosDetectados` / `CargasDetectadas` | Recursos espía que cuentan los mensajes de cada tipo que llegan al correo | Mismo patrón que los contadores de las baterías de `game_systems` y `main`: los tests verifican espías, no logs (en `MinimalPlugins` no hay subscriber y los `info!`/`error!` se descartan). |
| `OrdenGuardar`/`gatillo_guardar` y `OrdenCargar`/`gatillo_cargar` | Recurso-orden + sistema que escribe su evento delante del sistema de persistencia y se elimina a sí mismo | Mismo patrón que `GolpePendiente`/`gatillo_golpe` en la batería de `main`: el evento no se repite en fotogramas siguientes y el consumidor lo ve en el mismo frame (cursor por sistema de `MessageReader`). |
| `pulsar(app, tecla)` | Inserta `ButtonInput::<KeyCode>::default()` y pulsa la tecla | Sin ventana no hay teclado real; mismo patrón que `espacio_emite_evento_fin_de_turno` en `game_systems`. |
| `app_despliegue()` | `App` + `MinimalPlugins` + los 2 `Assets` que consume `desplegar_desde_reserva` + `DatosCampana`/`TesoreriaJugador` + un `TableroTactico` relleno como `dibujar_tablero_inicial` (solo `(0,1)` = Montana) | El despliegue lee el tablero para derivar la elevación (`Montana → Colina`); sin relleno, todo saldría `Llanura` y el test no fijaría la colina del héroe. |
| `veterano(nombre, es_heroe, velocidad, fatiga)` | Construye un `VeteranoGuardado` con números fijos (50/50 PV, 12/5, XP 10 nivel 1) | Fábrica para las reservas de los tests de despliegue; solo varían los cuatro campos que importan en cada caso. |
| `escribir_ron_despliegue(campana)` | Serializa una `DatosCampana` a RON y la escribe en `RUTA_GUARDADO` | Simula un guardado de la sesión anterior para que `desplegar_desde_reserva` lo lea (sin depender de ejecutar `sistema_guardar_campana` antes). |
| `entidad_unidad_en(app, coord)` / `hay_unidad_en(app, coord)` | Localizan la entidad `Unidad` que pisa `coord` (la primera exige una sola; la segunda responde si hay alguna) | Afirmar sobre el héroe/arquero/veterano por su casilla de despliegue y comprobar zonas vacías; mismo patrón que el homónimo de la batería de `main`. |
| `GuardiánDisco` / `disco_aislado()` | Mutex global (`OnceLock<Mutex<()>>`) que los tests con disco adquieren al empezar; borra `RUTA_GUARDADO` antes y en su `Drop` | `cargo test` corre los tests **en paralelo** y la ruta de guardado es una `const` fija: sin serialización, dos tests se pisarían el archivo. El `Drop` limpia incluso cuando un assert falla. Vive en `save_system::andamiaje_disco` (`pub(crate)`) porque **`main::tests` lo comparte**: sus tests montan la cadena real de `Startup`, que incluye `desplegar_desde_reserva` (lee disco). |

## Los 17 tests, por bloque

### Bloque 1 — Input F5/F9 (`detectar_input_guardado`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `f5_emite_evento_guardar_campana` | F5 pulsado → exactamente 1 `EventoGuardarCampana` y 0 cargas | El gatillo manual del guardado (GDD 04: «F5 = guardar»); si el mensaje dejara de viajar, `sistema_guardar_campana` se quedaría sordo y la campaña nunca se escribiría. | [save-f5_emite_evento_guardar_campana.svg](bateria-tests/save-f5_emite_evento_guardar_campana.svg) |
| `f9_emite_evento_cargar_campana` | F9 pulsado → exactamente 1 `EventoCargarCampana` y 0 guardados | El camino inverso (GDD 08: «F9 carga la última partida guardada» tras la derrota); fija que cada tecla dispara su propio mensaje y no toca el otro. | [save-f9_emite_evento_cargar_campana.svg](bateria-tests/save-f9_emite_evento_cargar_campana.svg) |
| `otra_tecla_no_emite_nada` | La A pulsada → 0 guardados y 0 cargas | Evita escrituras/lecturas de disco fantasma por teclas con otro uso en la partida; pareja del `otra_tecla_no_emite_fin_de_turno` de `game_systems`. | [save-otra_tecla_no_emite_nada.svg](bateria-tests/save-otra_tecla_no_emite_nada.svg) |
| `f9_en_victoria_esta_deshabilitado` | Fuera de `Victoria` el F9 carga (1 carga detectada); en `Victoria` el F9 **no** carga (sigue en 1) pero el F5 **sí** guarda (1 guardado) | Doc 029 / plan 093: cargar a media tienda de campaña pisaría la reserva y el oro recién reforzados con las compras y sacaría el estado sin la cadena `OnExit(Victoria)`. El gate vive en `detectar_input_guardado` (`Res<State<EstadoPartida>>`); el F5 sigue vivo en todos los estados. | [save-f9_en_victoria_esta_deshabilitado.svg](bateria-tests/save-f9_en_victoria_esta_deshabilitado.svg) |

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

### Bloque 4 — Despliegue (`desplegar_desde_reserva` / `desplegar_reserva_en_tablero`, docs 016/028/029)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `sin_archivo_despliega_la_escuadra_base` | Sin `.ron` y reserva vacía → spawnea **la oleada del doc 030** (orco + trasgo, nivel 1) y crea la escuadra base (héroe + arquero), fija oro y tesorería en 50 y los despliega en `(0,1)`/`(0,2)` con velocidad 15/10, mantenimiento 0/10 y PA 2/2; la elevación la manda el tablero (héroe `Colina` en la colina, arquero `Llanura`); **la reserva queda vacía** (la escuadra se consume al desplegar) — 4 unidades en total | Es el arranque de toda primera partida: la reserva del GDD 04 deja de ser un archivo de ida y vuelta y se materializa en el tablero, **con su oleada enemiga** (doc 030, plan 094). Fija además que la elevación sale del terreno (`(0,1)` es Montana → `Elevacion::Colina`), no de un valor fijo. El consumo es la invariante del plan 093: en batalla la reserva solo guarda no-desplegados. | [save-sin_archivo_despliega_la_escuadra_base.svg](bateria-tests/save-sin_archivo_despliega_la_escuadra_base.svg) |
| `con_archivo_carga_y_despliega_la_reserva` | Un `.ron` con 3 veteranos, oro 120 y `nivel_mapa_actual: 2` sobrescribe `DatosCampana`/tesorería, spawnea **la oleada escalada del nivel 2** (orco + trasgo + esqueleto) y despliega a los tres veteranos en las zonas `(0,1)`, `(0,2)`, `(-1,2)`, en orden; **la reserva se consume** (queda vacía) — 6 unidades en total | Cierra el bucle campaña↔batalla: lo que se guardó (oro, nivel de mapa, reserva) es lo que se despliega, y el nivel del archivo escala la oleada (doc 030). Sin esto, la reserva cargada no llegaría al tablero. | [save-con_archivo_carga_y_despliega_la_reserva.svg](bateria-tests/save-con_archivo_carga_y_despliega_la_reserva.svg) |
| `fatiga_resta_velocidad_al_desplegar` | Un veterano con velocidad 3 y `fatiga = 1` despliega con velocidad 1 (−2 con suelo de 1) | La fatiga del doc 015 («penaliza desplegar sin descansar») tiene efecto real en el despliegue; el suelo de 1 evita velocidades no positivas. | [save-fatiga_resta_velocidad_al_desplegar.svg](bateria-tests/save-fatiga_resta_velocidad_al_desplegar.svg) |
| `reserva_mas_larga_que_las_zonas_despliega_solo_cinco` | Con 6 veteranos solo se despliegan **5** (hay 5 zonas de despliegue: `(0,1)`, `(0,2)`, `(-1,2)`, `(1,1)`, `(-2,2)`); el sexto se queda en la reserva con su traza de aviso — sobre el tablero hay 7 unidades (5 veteranos + la oleada del nivel 1) | El bucle recorre las zonas y hace `drain(..desplegados)`: ninguna unidad se pierde ni se spawnea fuera del tablero, y el sobrante espera a la próxima batalla. El tope de 5 es `MAX_UNIDADES_EJERCITO` del doc 029 (plan 093): antes eran 3 zonas y el test se llamaba `…_solo_tres`. | [save-reserva_mas_larga_que_las_zonas_despliega_solo_cinco.svg](bateria-tests/save-reserva_mas_larga_que_las_zonas_despliega_solo_cinco.svg) |
| `archivo_corrupto_despliega_escuadra_base` | Basura en disco → el RON no parsea, la reserva en memoria sigue vacía y cae en la escuadra base (oro 50) **más la oleada del doc 030** (orco + trasgo: 4 unidades) sin panic | El arranque debe seguir jugable con un archivo corrupto (mismo espíritu que `archivo_corrupto_o_ausente_no_rompe_nada`, pero sobre el despliegue): la oleada spawnea como en cualquier despliegue, el `.ron` basura no interfiere. | [save-archivo_corrupto_despliega_escuadra_base.svg](bateria-tests/save-archivo_corrupto_despliega_escuadra_base.svg) |
| `desplegar_reserva_en_tablero_prioriza_la_memoria_sobre_el_disco` | Con reserva en memoria (el héroe descansado que preparó la cadena) **y** un `.ron` viejo con otros tres veteranos y oro 999: se despliega el héroe de la memoria (1 unidad en `(0,1)`), la reserva en memoria **se consume** (el archivo ni la pisa ni la recarga), nivel y tesorería quedan intactos | Regresión del doc 028 (plan 092): `desplegar_reserva_en_tablero` es el núcleo **solo-memoria** de la cadena `OnExit(Victoria)` —si leyera disco, el snapshot de la victoria (sin curación, fatiga 1) pisaría la reserva descansada y los veteranos se reemplazarían malheridos. La cadena completa la verifica la [batería de `battle_end_system`](bateria-tests-battle-end-system.md); aquí se fija la propiedad memoria-vs-disco con el guardián de disco compartido. | [save-desplegar_reserva_en_tablero_prioriza_la_memoria_sobre_el_disco.svg](bateria-tests/save-desplegar_reserva_en_tablero_prioriza_la_memoria_sobre_el_disco.svg) |

## Qué NO cubre todavía

- **El guardado automático de la victoria y el F9 de la derrota** (GDD 08): **ya existen** (plan
  089) — `verificar_fin_batalla` emite `EventoGuardarCampana` al ganar y el cartel «DERROTA
  TÁCTICA» ofrece F9 (`sistema_cargar_campana` devuelve a `EnCombate`) —, pero esta batería no los
  cablea: se fijan en la [batería de `battle_end_system`](bateria-tests-battle-end-system.md). Aquí
  se cubre el mecanismo de guardado/carga que esos disparadores activan.
- **La selección de despliegue del jugador** (doc 016 / GDD 04): `desplegar_desde_reserva` ya
  consume la reserva (bloque 4) y las zonas son **cinco** (`(0,1)`, `(0,2)`, `(-1,2)`, `(1,1)`,
  `(-2,2)`, desde el plan 093 — tope `MAX_UNIDADES_EJERCITO` del doc 029), pero el orden lo fija la
  reserva: no hay sitio donde el jugador elija dónde poner a cada veterano. Un sexto veterano
  (si la reserva crece más allá del tope) sigue esperando «se despliega sola, en orden, hasta
  llenar las zonas».
- **`nivel_mapa_actual`**: el recurso lo trae `Default` (0), `verificar_fin_batalla` lo incrementa
  al ganar (plan 089) y el guardado lo preserva tal cual, pero **no hay sistemas que escalen
  enemigos con él** (GDD 05 / doc 030, pendiente): la oleada enemiga del mapa nuevo aún no existe.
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
- [Batería de `shop_system`](bateria-tests-shop-system.md): la tienda de campaña (doc 029) consume
  esta misma reserva —los reclutas que compra entran con `recluta: true`, el guardado los fusiona
  con los supervivientes y el despliegue los consume—; su F9-bloqueado-en-Victoria se fija aquí
  (`f9_en_victoria_esta_deshabilitado`) porque el gate vive en `detectar_input_guardado`.