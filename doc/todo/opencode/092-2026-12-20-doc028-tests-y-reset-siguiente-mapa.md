# Plan 092 - doc 028: compilar la WIP `limpiar_y_preparar_siguiente_mapa`, testearla y documentarla

> Fecha: 2026-12-20 · Estado: **en curso** (código, tests y docs cerrados; push pendiente de
> confirmación del humano) · Origen: petición del humano tras cerrar el plan 091
> («puedes añadir los test nuevos de batte_end_system.rs y documentarlos») + WIP sin commitear en
> `src/battle_end_system.rs` y `src/main.rs` (esqueleto del doc 028: reinicio de mapa y reserva de
> veteranos descansados).

## Contexto verificado (2026-12-20)

- La WIP añade `limpiar_y_preparar_siguiente_mapa` (`battle_end_system.rs:174`) y lo registra en
  `OnExit(Victoria)` encadenado con `limpiar_cartel_resultado`, `dibujar_tablero_inicial`,
  `desplegar_desde_reserva` y `calcular_linea_de_tiempo` (`main.rs:164-173`).
- **No compila**: `DatosCamapana` (→ `DatosCampana`); `UnidadGuardad { id, iniciativa, … }` — el tipo
  real es `VeteranoGuardado` (save_system.rs:20), sin `id`, la velocidad vive en
  `Estadisticas.velocidad` (`PerfilCombate` no la tiene) y faltan `es_heroe` y `fatiga`;
  `ejercicio_reserva`/`ejercito_reserva` (→ `reserva_veteranos`); `orden_untidades` (→
  `orden_unidades`).
- **Falla de diseño**: `sistema_guardar_campana` escribe el snapshot de supervivientes (sin curación,
  fatiga 1) en el `.ron` en el fotograma de la victoria; en `OnExit(Victoria)`,
  `desplegar_desde_reserva` relee el `.ron` y **pisa** la reserva curada en memoria — los veteranos
  se reemplazarían sin curación en la app real, pero con curación en tests sin fichero
  (comportamiento divergente test↔app).
- **Decisiones (confirmadas por el humano)**:
  1. Helper solo-memoria `desplegar_reserva_en_tablero` (sin lectura de disco) para la cadena;
     `Startup` y F9 siguen con `desplegar_desde_reserva` (que lee disco).
  2. Fatiga **0** tras el descanso automático: curación +30 PV con tope en vida máxima.
  3. Helper compartido `reserva_de_supervivientes(query, curacion, fatiga)` en `save_system`, usado
     por `sistema_guardar_campana` con `(0, 1)` y por la cadena con `(30, 0)`.
- El test de victoria de la batería de `main` **no se ve afectado** (monta su propia app sin la
  cadena nueva). `MinimalPlugins` no trae assets de render: los tests de despliegue hacen
  `init_resource::<Assets<Mesh>>()` / `Assets<ColorMaterial>()` (patrón del bloque 4 de save).
- GDD 08:25 llama al marcador de casillas `CasillaMapaVisual`; el código usa `CasillaVisual`
  (desfase GDD↔código que se corrige en docs). El paso 4 del GDD 08 pide «nueva oleada enemiga
  escalada» en el despliegue: **no está implementada** → el doc 028 queda **parcial** (el escalado
  de oleadas es el doc 030, sin empezar).
- **Bug detectado al testear (2026-12-20)**: el test de cadena midió **300 de oro** (3 pagos).
  `verificar_fin_batalla` se dispara con `RemovedComponents<Unidad>`: el despawn de la limpieza se
  re-evaluaba como «0 enemigos vivos» → victoria repetida (oro y nivel gratis sin combate; en la app
  real, cada pulsación de ENTER farmeaba +100 oro y +1 nivel). **Fix**: recurso
  `PreparandoSiguienteMapa(bool)` — `limpiar_y_preparar_siguiente_mapa` lo levanta al terminar y
  `verificar_fin_batalla` lo consume (salta la evaluación) en el fotograma siguiente. El test
  `la_cadena_onexit_victoria_reemplaza_el_tablero_con_veteranos_descansados` lo fija.
- La cadena `OnExit(Victoria)` de `main.rs` necesita `.chain()`: los cinco sistemas se tocan los
  recursos unos de otros (`TableroTactico`, assets, `DatosCampana`…) y sin orden explícito Bevy
  panificaría al inicializar el schedule (igual que la cadena de `Startup`, que ya lo hacía).

## Fase 0 — Compilar la WIP con las decisiones

- [x] `save_system.rs`: helper `reserva_de_supervivientes` (naming canónico «Comandante (Héroe)» /
      «Veterano #n», `vida_actual = (vida + curacion).min(vida_maxima)`); refactor de
      `sistema_guardar_campana` para usarlo con `(0, 1)` (comportamiento idéntico al actual);
      split de `desplegar_desde_reserva` en lectura de disco + `desplegar_reserva_en_tablero`
      (núcleo solo-memoria con el fallback de escuadra base); `RUTA_GUARDADO` pasa a `pub(crate)`
      para las baterías que cruzan módulos. — 2026-12-20
- [x] `battle_end_system.rs`: `limpiar_y_preparar_siguiente_mapa` con los tipos reales — helper
      `(30, 0)`, `reserva_veteranos`, `orden_unidades`, query con `&EconomiaUnidad`, imports
      (`EconomiaUnidad`, `reserva_de_supervivientes`) y docstring «territorio». — 2026-12-20
- [x] `main.rs`: la cadena `OnExit(Victoria)` usa `desplegar_reserva_en_tablero` (el import de
      `desplegar_desde_reserva` se queda para la cadena de Startup) + `.chain()` en la tupla. — 2026-12-20
- [x] `cargo check` verde. — 2026-12-20
- [x] Extra (bug del doble pago): recurso `PreparandoSiguienteMapa`, flag levantada por
      `limpiar_y_preparar_siguiente_mapa` y consumida por `verificar_fin_batalla`; registro en
      `main.rs` y en los apps de test; el test de victoria de `main` inicializa el recurso. — 2026-12-20

## Fase 1 — Tests nuevos

- [x] Batería battle-end, bloque nuevo 5 «reset y siguiente mapa (doc 028)» (14 → **19** tests):
      reserva curada con tope y fatiga 0 / solo supervivientes; despawn de casillas, unidades e
      indicadores; reset de `TableroTactico`, `ColaIniciativa` y `EntornoBatalla`; nivel de campaña
      intacto; reserva vacía no pisa la campaña; y el end-to-end de la cadena
      (`la_cadena_onexit_victoria_reemplaza_el_tablero_con_veteranos_descansados`, que además fija
      el fix del doble pago). El `.ron` viejo se prueba en la batería de save (el test de cadena no
      registra `sistema_guardar_campana` → no toca disco). — 2026-12-20
- [x] Batería save, bloque 4, regresión del helper (15 → 16 tests):
      `desplegar_reserva_en_tablero_prioriza_la_memoria_sobre_el_disco`. Total del crate 344 → **350**. — 2026-12-20
- [x] `cargo test` verde (350 passed; 0 failed). — 2026-12-20

## Fase 2 — Documentación

- [x] Batería battle-end (`doc/tests/bateria-tests-battle-end-system.md`): cabecera 19 tests, bloque
      5 con su tabla, andamiaje nuevo y SVGs 1:1 (5 figuras nuevas). — 2026-12-20
- [x] Batería save (`doc/tests/bateria-tests-save-system.md`): fila del bloque 4 + SVG (1 figura). — 2026-12-20
- [x] TDD 01 (`doc/tdd/01-panorama-general.md`): fila de battle-end (recuento y mención del doc 028)
      y registro de `main.rs` (tupla `OnExit(Victoria)` nueva); además, anclajes de escena/spawners
      refrescados (`ESCENARIO_INICIAL` `:205`, enum `:194`, `configurar_escena` `:207`, spawners
      `:236`/`:283`, `desplegar_desde_reserva` `save_system.rs:207` + split del núcleo). — 2026-12-20
- [x] Mapa de arquitectura (`doc/arquitectura/readme.md`): fila de `desplegar_reserva_en_tablero`
      (system), fila nueva de `limpiar_y_preparar_siguiente_mapa`, recurso `PreparandoSiguienteMapa`,
      filas afectadas de battle_end/save/main y registros en `main.rs`; figuras sincronizadas
      (`mapa-general.svg`: paneles save/battle_end + contadores 35/8; `recursos-y-mensajes.svg`:
      tarjeta nueva de la flag + sección de mensajes corregida). — 2026-12-20
- [x] `TODO.md`: doc 028 → parcial (cadena de reinicio implementada; oleada enemiga escalada
      pendiente, doc 030 — nueva prioridad alta); recuentos 35 sistemas / 8 recursos / 16 save /
      19 battle-end / 350 tests. — 2026-12-20
- [x] GDD 08 (`doc/gdd/08-victoria.md`): marcador `CasillaMapaVisual` → `CasillaVisual`, fila de
      descanso/fatiga (fatiga 0 tras el reemplazo automático) y estado de las partes del 028;
      matriz del GDD readme: 028 📝 → 🟡 parcial, 350 tests. — 2026-12-20
- [x] Firmar este plan conforme se avance (`— 2026-12-20`). — 2026-12-20

## Fase 3 — Verificación y cierre

- [x] `cargo test` completo (350 passed, 0 failed); `verificar-1a1.py` (350 ↔ 350); parseo XML +
      `viewBox` + `medir-svg.py` de los 6 SVG nuevos (tras corregir desbordes); revisión **visual**
      en navegador (servidor 8767 matado al final). — 2026-12-20
- [x] Commit corto en imperativo (código + tests + docs + plan en el mismo commit). — 2026-12-20
- [ ] Push a `origin/main` (confirmar con el humano antes).