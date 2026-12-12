# Plan 069 — HUD táctico (019): tests, batería nueva y sync de docs

> Fecha: 2026-12-12 · Estado: ✅ completado · Puerta de entrada: WIP sin commitear del humano
> sobre `src/ui_system.rs` (nuevo módulo: 2 componentes marcadores `TextoInfoEntorno` /
> `TextoInfoUnidad` y 2 sistemas — `configurar_hud_tactico` en Startup y `actualizar_hud_tactico`
> en Update) y su registro en `src/main.rs` (el Startup pasa a 5 eslabones y el Update a 16
> sistemas). Pedidos como «crear los test del nuevo fichero de ui_systems.rs, con el fichero que
> documenta los test, y actualizar la documentación del proyecto».
> Decisiones del humano en la sesión: **limpieza completa de typos y estilo** de las líneas nuevas
> del WIP, **8 tests** (1 de construcción + 7 de actualización) y **GDD 09: el 019 pasa a ✅ con
> nota de desviación** (la implementación es un panel-ficha único, no la barra inferior en dos
> columnas del 032, que sigue 📝).

## Contexto

Tras el commit `e2cc9b8` el humano añadió, sin commitear:

- `src/ui_system.rs` (143 líneas): el HUD del doc 019 — barra superior (Oro, Ronda, Momento,
  Clima + ayuda de teclas, dorada `srgb(0.95,0.85,0.45)` sobre `srgba(0.08,0.10,0.14,0.85)`,
  fuente 18) y panel inferior de la unidad activa (ficha completa: bando, nivel, XP/umbral, PV,
  PA, ataque, defensa, alcance, rasgos; fuente 16, ancho máx. 420). Compila sin errores
  (`cargo check` limpio de nuevos avisos).
- `src/main.rs`: `mod ui_system` + `use ui_system::*`, `configurar_hud_tactico` al final del
  Startup encadenado y `actualizar_hud_tactico` al final de la tupla de Update. Los comentarios
  del registro tienen typos («Construy los panels», «pantañña») y el comentario de
  `mod save_system` se desplazó al `mod ui_system`.
- No existe batería de tests para el módulo ni entrada en `verificar-1a1.py`.

## Fase 1 — Limpieza del WIP (solo estilo)

- [x] `src/ui_system.rs`: typos y acentos («Sistem startup» → «Sistema de Startup», «raiz» →
      «raíz», «Tesoreria» → «Tesorería», secciones numeradas consistentes), quitar la línea en
      blanco entre el `///` y cada fn (doc-comment pegado, mismo patrón que el plan 068). — 2026-12-12
- [x] `src/main.rs`: restaurar el comentario de `mod save_system` a su línea, comentario propio
      para `mod ui_system`, y corregir las trazas de registro («Construy los panels HUD al
      arrancar» → español correcto; «pantañña» → «pantalla»). — 2026-12-12

## Fase 2 — Tests (`ui_system::tests`, 8, con `MinimalPlugins`)

- [x] Andamiaje `app_hud()`: `MinimalPlugins` + los 3 recursos (`TesoreriaJugador`,
      `EntornoBatalla`, `ColaIniciativa`) + Startup `configurar_hud_tactico` + Update
      `actualizar_hud_tactico`; helper `unidad_en(app, ...)` con el bundle que lee la query de la
      ficha (`Unidad`, `Estadisticas`, `PuntosAccion`, `PerfilCombate`, `Experiencia`). — 2026-12-12
- [x] Bloque 1 (construcción): `el_hud_crea_los_dos_paneles_con_sus_textos_iniciales`. — 2026-12-12
- [x] Bloque 2 (actualización en vivo): — 2026-12-12
  - [x] `la_barra_superior_refleja_oro_ronda_momento_y_clima` — 2026-12-12
  - [x] `sin_cambios_en_tesoreria_ni_entorno_el_texto_no_se_refresca` — 2026-12-12
  - [x] `al_cambiar_el_oro_la_barra_superior_se_refresca` — 2026-12-12
  - [x] `el_panel_de_unidad_muestra_la_ficha_completa_de_la_unidad_activa` — 2026-12-12
  - [x] `la_unidad_enemiga_se_muestra_como_enemigo` — 2026-12-12
  - [x] `cola_vacia_el_panel_de_unidad_no_se_toca` — 2026-12-12
  - [x] `la_entidad_activa_invalida_no_rompe_el_panel` — 2026-12-12
- [x] `cargo test` en verde (208 esperados). — 2026-12-12

## Fase 3 — Docs y SVGs (regla 1:1)

- [x] 8 SVGs nuevos en `doc/tests/bateria-tests/` (`ui-<test>.svg`), hoja de estilo común, cada
      uno parseable como XML con `viewBox`. — 2026-12-12
- [x] Nueva `doc/tests/bateria-tests-ui-system.md`: cabecera, cómo ejecutarlos, andamiaje,
      bloques 1-2 y «Qué NO cubre» (renderizado real, barra de 032, bloqueo de clics sobre UI). — 2026-12-12
- [x] `doc/tests/verificar-1a1.py`: entrada `BATERIAS` para `ui_system`. — 2026-12-12
- [x] `doc/arquitectura/readme.md`: filas de los 2 componentes y los 2 sistemas, lectores de
      `TesoreriaJugador`/`ColaIniciativa`/`EntornoBatalla`/`Estadisticas`/`PuntosAccion`/
      `PerfilCombate`/`Experiencia` pasa a incluir la UI, cadena de arranque con el HUD, tabla de
      Bevy prestado (`Node`/`Text`/`BackgroundColor`), recuento de sistemas (21: 5+16) y
      recomputación de los greps del pie. — 2026-12-12
- [x] `doc/arquitectura/assets/readme/mapa-general.svg`: caja nueva del módulo `ui_system`
      (lienzo más alto), recuentos del pie (21 sistemas, Startup → HUD). — 2026-12-12
- [x] `doc/gdd/09-ui-controles.md`: sección HUD con el 019 ✅ y nota de desviación (panel-ficha
      único; 032 sigue 📝); `doc/gdd/readme.md`: matriz 019 → ✅. — 2026-12-12
- [x] `TODO.md`: línea del HUD partida en 019 `[x]` y 032 `[ ]`; recuento de sistemas
      registrado (21). — 2026-12-12
- [x] `doc/tests/bateria-tests-main.md`: recuento de crate desfasado (192 → 208). — 2026-12-12

## Fase 4 — Puertas y cierre

- [x] `python doc/tests/verificar-1a1.py` en verde y `cargo test` en verde. — 2026-12-12
- [x] Parseo XML + `viewBox` de los SVGs nuevos/modificados y revisión visual en navegador
      (`http.server` + Playwright). — 2026-12-12
- [x] Firma de este archivo con fecha. — 2026-12-12
- [x] Commit único (código + tests + docs + mapa), sin push salvo petición. — 2026-12-12

## Notas de ejecución (más de lo que pedía el plan)

- **Citas `main.rs` resincronizadas** en el mapa de arquitectura: el WIP del humano desplazó las
  líneas y el readme citaba `configurar_escena` en `main.rs:103` (ahora 113), el spawn del enemigo
  en `main.rs:116` (ahora 126) y la ventana en `main.rs:46` (ahora 50). Verificadas con grep.
- **Deuda 16 nueva** en el mapa: el HUD se come los clics del tablero (la raíz `Node` cubre el
  100 % de la ventana y `detectar_clic_tablero` no comprueba la UI); el arreglo llega con el
  doc 046/minimapa. La batería de `ui_system` lo apunta en «Qué NO cubre».
- **Fila de `PuntosAccion`** del mapa: se le añadía también `actualizar_indicadores_rango` como
  lector (la puerta PA ≥ 1 de la activa ya estaba en la firma del sistema pero no en la tabla).
- Las citas desfasadas de docs **teóricos/históricos** (`doc/tdd/`, `doc/conceptos/`) siguen
  siendo fotografía de su fecha y **no** se resincronizan (misma decisión que el plan 068).