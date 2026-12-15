# Plan 085 - Paso 025: tests de `vfx_system`, batería documentada y SVGs

> Fecha: 2026-12-15 · Estado: **completado** · Spec: [doc 025](../../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md)
> Decisiones confirmadas por el humano el 2026-12-15 (herramienta de preguntas): (1) **sí**
> actualizar el mapa de arquitectura en esta sesión (hoy no incluye `vfx_system` en absoluto);
> (2) alcance **solo tests + docs + SVGs** — sin cablear en `main.rs` (el emisor en combate,
> deuda 15 del mapa, queda para un plan propio).

## Contexto verificado (2026-12-15)

- `src/vfx_system.rs` existe (**untracked**, copia del doc 025): `EventoTextoFlotante`
  (`Message`), `TextoFlotanteAnimado` (`Component`), `generar_textos_flotantes` y
  `animar_textos_flotantes`. 85 líneas, **cero tests**.
- `src/main.rs` (modificado) declara `mod vfx_system;` pero **no registra** el mensaje ni los
  dos sistemas → código muerto; el comentario «el HUD táctico del doc 019 (plan 069)» quedó
  pegado a la línea nueva (pertenece a `ui_system`).
- **El crate no compila**: Bevy 0.20.1 exige `FontSize` en `TextFont.font_size` y el doc 025
  escribe `font_size: 20.0` (API antigua) → E0308 en `vfx_system.rs:44`. Manual Bevy 0.20.1
  verificado: `pub enum FontSize { Px(f32), Vw, Vh, VMin, VMax, Rem }`.
- Andamiaje de tests del repo: `MinimalPlugins` (nunca `DefaultPlugins`), tiempo falseado con
  `TimeUpdateStrategy::ManualDuration(1/60)` + frame de calentamiento (`camera_system.rs:132`),
  mensajes con `add_message` + `write_message` (bloques de `environment_system`/`game_systems`),
  cursor del reader como contrato (`el_cursor_del_reader_no_repite_*`).
- Contrato de diseño: [GDD 03 — Combate](../../gdd/03-combate.md) §«Números flotantes» (025) 📝:
  `−X` rojo subiendo a **45 px/s** durante **1.1 s** en **Z=20**; canal desacoplado
  `EventoTextoFlotante`. El GDD **no** pasa a ✅ (el paso 025 sigue incompleto: sin emisor ni
  registro en `main.rs`).
- Mapa de arquitectura (foto plan 080): sin filas de vfx; greps del pie desfasados
  (50→52 líneas de `derive`, 30→32 propias).

## Fase 0 — Arreglar la compilación (bloqueante)

- [x] `src/vfx_system.rs:44`: `font_size: 20.0` → `font_size: FontSize::Px(20.0)` — 2026-12-15
- [x] `src/main.rs`: devolver el comentario «el HUD táctico del doc 019 (plan 069)» a
      `mod ui_system;` y dejar `mod vfx_system;` con comentario propio (doc 025) — 2026-12-15
- [x] `cargo check` en verde como línea base (10 avisos: 6 preexistentes + 4 de código muerto
      de vfx por no estar registrado) — 2026-12-15

## Fase 1 — Tests (`mod tests` en `src/vfx_system.rs`, App + MinimalPlugins)

Andamiaje: `app_vfx()` con `MinimalPlugins` + `add_message::<EventoTextoFlotante>()` + los dos
sistemas en `Update` (tupla suelta, espejo de `main.rs`) + `TimeUpdateStrategy::ManualDuration`
de 1/60 s con frame de calentamiento; gatillos con `write_message` y spawns manuales de
`TextoFlotanteAnimado` para los tests de animación.

- [x] Bloque 1 — Generación (5): `un_evento_genera_un_texto_sobre_su_hexagono`,
      `el_texto_nace_con_temporizador_1_1s_y_velocidad_45`,
      `varios_eventos_en_un_frame_generan_varios_textos`, `sin_eventos_no_genera_textos`,
      `el_cursor_del_reader_no_repite_la_generacion` — 2026-12-15
- [x] Bloque 2 — Animación (5): `el_texto_sube_a_45_pixeles_por_segundo`,
      `la_opacidad_baja_de_1_a_0_en_1_1_segundos`, `el_texto_desaparece_al_cumplir_su_ciclo`,
      `varios_textos_se_animan_de_forma_independiente`, `sin_textos_el_animador_no_toca_nada` — 2026-12-15
- [x] Bloque 3 — Integración (1): `cadena_completa_de_un_texto_flotante` (evento → spawn →
      subida → fundido → despawn, con el frame de retardo de los `Commands`) — 2026-12-15
- [x] `cargo test vfx_system` en verde (11 tests) y `cargo test` completo sin regresiones —
      2026-12-15 (306 en total: 295 + 11)

## Fase 2 — Batería documentada y SVGs

- [x] `doc/tests/bateria-tests-vfx-system.md` con el formato de las baterías existentes
      (cabecera con recuento y enlaces, cómo ejecutarlos, andamiaje, tablas por bloque con
      columna «Figura», «Qué NO cubre todavía», «Relación con el resto») — 2026-12-15
- [x] 11 SVGs `doc/tests/bateria-tests/vfx-<slug>.svg` (regla 1:1, hoja de estilo común) —
      2026-12-15 (uno corregido tras `medir-svg.py`: la línea de código de la rampa de opacidad
      se salió por la derecha y se movió a x=40)
- [x] `doc/tests/verificar-1a1.py`: entrada `"doc/tests/bateria-tests-vfx-system.md":
      "vfx_system"` (+ `EXENTAS` si hubiera figura de andamiaje) — 2026-12-15. **Extra fuera de
      alcance estricto**: la batería de `camera_system` (commit 4c4ab9f) nunca se añadió a
      `BATERIAS` y sus 19 figuras salían como huérfanas; se añadió su entrada y el chequeador
      queda en verde completo (13 baterías, 312 figuras / 306 citas)
- [x] Verificación: XML parsea + `viewBox` + `medir-svg.py` en verde + rutas resuelven +
      `verificar-1a1.py` en verde + revisión visual en navegador — 2026-12-15 (hoja de contacto
      con las 11 figuras servida por HTTP local y capturada con Playwright: sin recortes,
      solapamientos ni glifos tofu; los temporales `_hoja-vfx.*` se borraron)

## Fase 3 — Sync del mapa de arquitectura y cierre

- [x] `doc/arquitectura/readme.md`: filas de `EventoTextoFlotante` (Message),
      `TextoFlotanteAnimado` (Component) y los 2 sistemas, marcados como **no registrados**
      (código muerto, como `CasillaBajoCursor`/deuda 15); recuentos de los greps del pie
      sincronizados (52 líneas / 32 propias); figura afectada si cambia el grafo — 2026-12-15
      (intro, secciones 1/2/4, deuda 15 ampliada y figura `recursos-y-mensajes.svg` con la
      fila 9; de paso corregido en esa figura el «23 sistemas / 18 en Update» obsoleto desde
      el plan 082 → «25 / 20», y el recorte preexistente del `emisor` de `EventoSubidaNivel`)
- [x] `TODO.md`: apuntar la batería de vfx en el ítem 145 (doc 025) sin marcarlo como hecho —
      2026-12-15
- [x] `doc/Parte2-motor-ia/readme.md` (petición humana al cerrar la sesión): recuento a
      2026-12-15 con 306 tests y planes hasta 085; fila 025 de ❌ a **🟡** (módulo y 11 tests
      hechos, cableado y emisor pendientes); notas de orden y del GDD actualizadas — 2026-12-15
- [x] Verificación final: `cargo test` completo en verde + `verificar-1a1.py` en verde —
      2026-12-15 (306 tests; reejecutado tras el WIP externo de `combat_system.rs`, ver abajo)
- [x] Commit (mapa + código en el mismo commit, regla de AGENTS.md) — 2026-12-15
- [x] Firmar este plan con fecha y mencionar su ruta al cerrar la sesión — 2026-12-15
      (`doc/todo/opencode/085-2026-12-15-tests-vfx-system.md`)

## Notas de cierre (2026-12-15)

- **WIP externo en `src/combat_system.rs` (no commiteado aquí)**: al reejecutar `cargo test`
  apareció un cambio ajeno a esta sesión — `use crate::vfx_system::EventoTextoFlotante;` +
  parámetro `mut ev_vfx: MessageWriter<EventoTextoFlotante>` en `procesar_combate`, **sin
  ninguna escritura** al evento (emisor a medio hacer, deuda 15). No se tocó ni se incluye en
  el commit del plan 085: queda para su propia sesión (quien lo escribió sabrá si le falta el
  `write` o si es andamiaje).
- **Árbol en edición paralela al cerrar**: entre las 21:00 y 21:05 el mismo fichero externo
  pasó de compilar (306 tests en verde a las 21:00; luego 34 fallos por el `MessageWriter` sin
  `add_message` en los App de test) a **no compilar** (E0425 `hubo_flanqueo` en
  `combat_system.rs:206`). El commit de este plan quedó **en pausa**: se hará cuando el humano
  confirme que la edición ajena terminó; los entregables del 085 (tests, batería, SVGs, mapa,
  plan) estaban verificados en verde antes de ese estado intermedio.
- **Desbordes preexistentes en `recursos-y-mensajes.svg`** (panel de recursos, 1-2 px fuera de
  caja en tres líneas: `economia_ronda, cargar y desplegar (066)`, `economia_ronda, guardar y
  desplegar (066)`, `movimiento, indicadores, bono, despliegue`): ya fallaban así en HEAD con
  `medir-svg.py` (el chequeador nunca se aplicó a las figuras de arquitectura). Fuera de
  alcance de este plan; se dejan apuntados para un repaso de figuras.
- **Resolución (2026-12-15, commit final)**: el humano confirmó que la edición ajena (emisor en
  `combat_system.rs` + cableado en `main.rs` + `add_message` de test en `ai_system.rs`) había
  terminado y optó por **commitear todo junto** en un único commit. El cableado completa el doc 025
  (módulo + 11 tests + `add_message`/sistemas en `main.rs` + emisores del «−X»/«¡FLANQUEO!» rojo y
  del «¡NIVEL!» dorado), así que el GDD 03 §«números flotantes» pasa a ✅, la fila 025 de la Parte2 a
  ✅ y el ítem 145 de `TODO.md` queda marcado. El mapa de arquitectura se re-sincronizó a «vfx
  registrado + con emisor» —la deuda 15 queda reducida a `EventoSubidaNivel` sin lector— y la deuda 2
  refleja los `.after()` del cableado. `cargo test`: **306 en verde**.