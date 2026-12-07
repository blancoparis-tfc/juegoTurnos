# Plan 035 — Revisión visual y mejora de TODOS los diagramas del repo (SVG)

> Plan de sesión 2026-12-06, **en ejecución** (este es el fichero vivo del repo; la copia de
> trabajo quedó en `C:\Users\blanc\.opencode\plan\`). Cada casilla se firma con `— AAAA-MM-DD`
> al completarla.

## Reglas del humano (no negociables)

1. **NO hacer commit**: todos los cambios quedan en el working tree para que el humano revise
   antes de decidir el commit. El plan se firma igualmente, pero sin commitear.
2. **Copia `_old` por figura mejorada**: antes de tocar un SVG que vaya a mejorarse, copiar el
   original a `<mismo-carpeta>/<nombre>_old.svg`. Así conviven la versión antigua (`_old`) y la
   nueva (mismo nombre que citan los md — los enlaces no se rompen).
3. **Revisión visual obligatoria de cada figura**: comprobar que ningún texto se solapa, que no
   se cortan/recortan partes del diagrama (bordes, cajas, glifos), que no hay tofu (☾ ① ② ③,
   emojis en texto pequeño) y que se lee bien a tamaño real.

## Contexto y baseline (medido el 2026-12-06, solo lectura)

- **Inventario** (medido 2026-12-06): **178 SVG en `doc/`**: `tests/bateria-tests` 84,
  `conceptos` 70 (hex_grid 23, sistema_combate 25, ecs 19, turnos 3), `gdd` 19, `arquitectura` 5.
  Fuera de `doc/` hay 3 más: 2 de `target\doc\static.files` (artefactos de build) y 1
  **`deriva-hexagonal.svg` suelto en la raíz del repo**, versionado en git y con contenido
  **distinto** al de `doc/conceptos/hex_grid/assets/deriva-hexagonal.svg`. Los tres quedan fuera
  de scope de esta revisión, pero el suelto se señala en 0.1 para decidir con el humano.
- **`python doc/tests/medir-svg.py --todo`** (estimador de anchos de texto: desbordes y solapes):
  exit 1 con **82 problemas en 10 ficheros**: 44 DESBORDE CAJA, 17 DESBORDE PÁGINA,
  17 SOLAPE CAJA, 4 SOLAPE TEXTOS. Los 168 restantes salen OK por programa.
- **Ficheros con problemas del baseline** (candidatos prioritarios; entre paréntesis nº de
  avisos):
  1. `conceptos/sistema_combate/assets/intencion-contextual-del-clic/un-clic-tres-ramas.svg` (19)
  2. `gdd/assets/03-combate/contraataque.svg` (18)
  3. `gdd/assets/01-tablero/capas-z.svg` (15)
  4. `gdd/assets/06-entorno/ciclo-dia-noche.svg` (13)
  5. `conceptos/sistema_combate/assets/altura/altura-vs-terreno.svg` (6)
  6. `conceptos/ecs/assets/el-centinela-imposible/tres-formas-de-spawn.svg` (4)
  7. `conceptos/hex_grid/assets/readme/invariante-constructores.svg` (3)
  8. `conceptos/hex_grid/assets/readme/tabla-vecinos.svg` (2)
  9. `conceptos/sistema_combate/assets/curva-de-nivel/escalera-umbral.svg` (1)
  10. `conceptos/sistema_combate/assets/flanqueo-colectivo/multi-rasgo.svg` (1)
- **Herramientas existentes**: `doc/tests/medir-svg.py` (acepta ficheros, directorios y `--todo`;
  revisa XML, viewBox, desbordes y solapes estimados) y `doc/tests/verificar-1a1.py` (tests ↔
  filas ↔ figuras de `bateria-tests`). **Ojo**: el verificador 1:1 tratará los `*_old.svg` como
  figuras huérfanas → hay que enseñarle a ignorarlos (paso 1.1) o la regla 1:1 se romperá en
  cuanto se cree la primera copia.
- Estilos canónicos y verificación SVG: `AGENTES.md` → «Documentación visual» (hex pointy-top
  r=15, fondo `#0f172a` rx=12, vacíos `#1e293b`/borde `#334155`, acentos cian `#38bdf8`, ámbar
  `#f59e0b`, rojo `#f87171`, verde `#4ade80`, azul `#60a5fa`, `viewBox` autoescalado con
  `width="100%"`, fuente system-ui).

## Metodología de revisión por figura (se aplica a las 178)

Para cada SVG:

1. **Programa**: `python doc/tests/medir-svg.py <fichero>` → anotar avisos.
2. **Visual**: abrir el SVG en navegador headless (playwright, `file:///...`, viewport ~720 px de
   ancho, captura de página completa al tamaño natural) e inspeccionar la captura: solapes de
   texto, partes recortadas por bordes/cajas/viewBox, glifos tofu, contraste y legibilidad,
   coherencia con la hoja de estilo.
3. **Veredicto** (se anota en la casilla):
   - `OK` — sin cambios.
   - `IMPROVE` — hay error o mejora posible → **copiar `_old` primero** y editar el original:
     `Copy-Item x.svg x_old.svg` → corregir `x.svg` → re-medir (0 avisos) → re-capturar y
     re-inspeccionar → firmar la casilla con qué se corrigió.
4. Si un problema programático es un **falso positivo** del estimador (p. ej. texto corto medido
   con avance excesivo), documentarlo en la casilla y dejar la figura intacta.

## Paso 0 — Baseline e inventario exacto

- [x] **0.1** Recuento exacto de SVG por carpeta (ya medido: 84+70+19+5 = 178 en `doc/`; el
      reparto coincide con los bloques A–D) y guardar la salida de `medir-svg.py --todo` como
      baseline de la sesión. Al cerrar, **preguntar al humano** qué hacer con el
      `deriva-hexagonal.svg` suelto en la raíz (¿borrar? ¿mover a `doc/`?) — no tocarlo sin
      confirmación. — Recuento confirmado (tests 84, conceptos 70, gdd 19, arquitectura 5);
      baseline guardado en `%TEMP%\baseline-035.txt` (exit 1, 82 avisos conocidos); el suelto
      quedó apuntado para la pregunta de cierre, **resuelta**: el humano decidió **dejarlo tal
      cual** (no se toca en esta sesión ni en ninguna) — 2026-12-06
- [x] **0.2** Confirmar que los 178 parsean como XML y tienen `viewBox` (lo reporta el propio
      medidor; anotar excepciones). — Sin excepciones: 0 «XML MAL FORMADO» y 0 «FALTA viewBox»
      en el baseline — 2026-12-06
- [x] **0.3** Baseline de `verificar-1a1.py` → exit 0. — 31/10/20/18 tests, 84 figuras ↔ 79
      citas, «1:1 EN VERDE» — 2026-12-06

## Paso 1 — Herramientas

- [x] **1.1** Enseñar a `doc/tests/verificar-1a1.py` a **ignorar `*_old.svg`** (filtro por nombre
      al listar figuras) para que la regla 1:1 siga en verde durante la revisión. Verificar: con
      un `_old` de prueba creado y borrado, el script sigue dando exit 0. — Filtro añadido
      (`endswith("_old.svg")` en `figuras_reales`); probado con un `prueba-filtro_old.svg`
      ficticio: sigue contando 84 figuras y exit 0, y sin él también — 2026-12-06
- [x] **1.2** (Solo si hiciera falta) Ajuste menor del medidor para falsos positivos detectados — medidor con un solo ajuste: ignora `*_old.svg` (archivaban los defectos a propósito, como en 1.1 con verificar-1a1). Sus avisos de las 178 se cruzaron contra el chequeo exacto con métricas de navegador (Edge headless) y son falsos positivos del estimador de anchos: 82 en el baseline, 76 tras las mejoras de esta sesión (los 4 restantes cayeron al corregir sus ficheros); la herramienta exacta de la sesión vive fuera del repo (`check_geometria.py`); excepciones documentadas en las casillas B10, B11, B24, B26, B30, B33, B49, D1, D5 y D8 — 2026-12-06
      en la revisión — cualquier cambio de script se documenta en la casilla.

## Bloque A — Figuras de `doc/tests/bateria-tests` (84)

Prioridad: ninguna del baseline (todas OK por programa), pero **revisión visual igualmente
obligatoria**. Un paso por figura; el veredicto se anota en la casilla.

- [x] **A1** `combate-aliado_adyacente_con_rasgo_distinto_anula_defensa.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A2** `combate-aliado_adyacente_mismo_rasgo_no_flanquea.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A3** `combate-aliado_hibrido_aporta_el_rasgo_nuevo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A4** `combate-andamiaje.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A5** `combate-anillo-mundo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A6** `combate-atacante_solo_no_flanquea.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A7** `combate-atacante_ya_muerto_no_produce_nada.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A8** `combate-atacar_hacia_arriba_no_da_bono.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A9** `combate-bonos_apilados_multiplicador_140.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A10** `combate-cuatro-golpes.svg` — IMPROVE — las etiquetas informativas fs 7 caían en la misma baseline entre hexágonos separados 26 u: bajadas bajo el hexágono y escalonadas (y 10→24 / 10→36); re-chequeo 0 avisos — 2026-12-06
- [x] **A11** `combate-enemigo_adyacente_no_aporta_flanqueo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A12** `combate-escenario-dorado.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A13** `combate-guardas-y-cursor.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A14** `combate-hibridos-y-vacios.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A15** `combate-la_victima_desaparece_del_mundo_y_el_asesino_no.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A16** `combate-mismo_rasgo_enfrentados_no_da_ventaja.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A17** `combate-muerte-xp-despawn.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A18** `combate-sin_rasgos_no_hay_ventaja.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A19** `combate-suelo-y-cuesta.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A20** `combate-suelo_de_dano_minimo_uno.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A21** `combate-triangulo-seis-pares.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A22** `combate-triangulo_al_reves_no_da_ventaja.svg` — IMPROVE — el caption y la línea de fichero iban a 8 u de la fórmula (se tocaban): bajados a 230/244, el espaciado de 14 u del resto de la batería — 2026-12-06
- [x] **A23** `combate-ventaja_de_rasgo_suma_25_por_ciento.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A24** `coordenada-como-clave-hashmap.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A25** `desigualdad-triangular.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A26** `direcciones-opuestas-d-y-d3.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A27** `distancia-por-maximo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A28** `distancia-seis-vecinos-es-uno.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A29** `distancia-valores-conocidos.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A30** `hex-a_pixel_es_lineal_con_la_suma.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A31** `hex-a_pixel_es_proporcional_al_radio.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A32** `hex-a_pixel_origen_es_cero.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A33** `hex-a_pixel_seis_vecinos_a_la_distancia_correcta.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A34** `hex-a_pixel_signo_y_invertido.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A35** `hex-constructor_calcula_s_y_preserva_q_r.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A36** `hex-distancia_a_es_simetrica.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A37** `hex-distancia_a_mismo_punto_es_cero.svg` — IMPROVE — igual que A22: caption y fichero bajados a 230/244 (estaban a 8 u de la fórmula) — 2026-12-06
- [x] **A38** `hex-invariante_se_mantiene_en_rejilla.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A39** `hex-obtener_todos_los_vecinos_excluye_el_origen.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A40** `hex-obtener_todos_los_vecinos_son_los_seis_adyacentes.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A41** `hex-suma_de_vector_direccion_mantiene_invariante.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A42** `hex-suma_elemento_neutro.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A43** `juego-destino_fuera_del_tablero_no_mueve_ni_gasta_pa.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A44** `juego-destino_no_adyacente_se_descarta.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A45** `juego-dos_ordenes_en_el_mismo_frame_se_procesan_en_orden.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A46** `juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A47** `juego-la_orden_no_se_repite_al_siguiente_frame.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A48** `juego-linea_de_tiempo_ordena_por_velocidad_descendente.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A49** `juego-movimiento_con_cola_vacia_no_panica.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A50** `juego-movimiento_gasta_punto_y_mueve_al_este.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A51** `juego-movimiento_sin_puntos_no_actua.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A52** `juego-solo_se_mueve_la_unidad_activa_de_la_cola.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A53** `pixel-barrido-invariante-siempre-valido.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A54** `pixel-barrido-la-casilla-mas-cercana.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A55** `pixel-ida-y-vuelta-disco-radio-3.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A56** `pixel-proyeccion-origen-vecinos.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A57** `pixel-redondeo-cubico-eje-mayor-error.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A58** `pixel-redondeo-cubico-empates.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A59** `pixel-signo-y-espejo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A60** `pixel-valor-clic-006.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A61** `pixel-valores-conocidos-ejes.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A62** `pixel-vertice-empate-determinista.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A63** `render-cambio-posicion.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A64** `render-casillas_en_posiciones_pixel_esperadas.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A65** `render-casillas_tienen_malla_material_y_transform.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A66** `render-clic-camara-desplazada.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A67** `render-clic-casilla-mas-cercana.svg` — IMPROVE — «arriba» pisaba la segunda sonda azul y quedaba pegada a «-20 px»: movida a la izquierda de la cruz verde (anchor end, 144,134) — 2026-12-06
- [x] **A68** `render-clic-centro-casilla.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A69** `render-clic-cursor-fuera.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A70** `render-clic-dos-camaras.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A71** `render-clic-sin-camara.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A72** `render-clic-sin-pulsacion.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A73** `render-clic-sin-ventana.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A74** `render-dibujar_tablero_rellena_el_mapa_logico.svg` — IMPROVE — caption y fichero a 256/270 (iban a 10 u de la fórmula y desbordaban la caja ASERCIONES por abajo) — 2026-12-06
- [x] **A75** `render-ignoradas_entidades_sin_unidad.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A76** `render-las_nueve_casillas_comparten_malla.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A77** `render-rejilla-3x3-colina.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A78** `render-sincronizar-antes-despues.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A79** `render-solo_la_colina_es_marron.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A80** `render-unidad-z10.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A81** `vecino-envuelve-la-direccion.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A82** `vecino-ida-y-vuelta-tres-iteraciones.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A83** `vecinos-direccionales-suman-cero.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **A84** `vecinos-seis-casillas-distintas.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06

## Bloque B — Figuras de `doc/conceptos` (70)

Incluye los 7 ficheros prioritarios del baseline (marcados ★). Un paso por figura.

### B.1 `conceptos/hex_grid` (23)

- [x] **B1** `assets/coordenadas-cubicas.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B2** `assets/deriva-hexagonal.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B3** `assets/desigualdadTriangular.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B4** `assets/tablero_hexagonal_invariante.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B5** `assets/discos-y-anillos-de-rango/anillo-recortado-por-mapa.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B6** `assets/discos-y-anillos-de-rango/bounding-box-cubico.svg` — IMPROVE — el pie del fichero se solapaba con la columna derecha de pseudocódigo (6 u entre líneas): bajado a 246/258 — 2026-12-06
- [x] **B7** `assets/discos-y-anillos-de-rango/disco-vs-anillo-radio-2.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B8** `assets/geometria-del-hexagono/hexagono-anatomia.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B9** `assets/geometria-del-hexagono/pointy-vs-flat.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B10** ★ `assets/readme/invariante-constructores.svg` (baseline: 3 avisos) — OK — los 3 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto con métricas de navegador: 0; inspección visual: sin solapes ni recortes) — 2026-12-06
- [x] **B11** ★ `assets/readme/tabla-vecinos.svg` (baseline: 2 avisos) — OK — los 2 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **B12** `assets/readme/a-pixel.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B13** `assets/readme/distancia-max.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B14** `assets/readme/proposito.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B15** `assets/readme/suma-vector.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B16** `assets/readme/tablero-hashmap.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B17** `assets/redondeo-cubico-y-picking/despeje-paso-a-paso-006.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B18** `assets/redondeo-cubico-y-picking/ejemplo-006-en-tablero.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B19** `assets/redondeo-cubico-y-picking/ida-y-vuelta-a-pixel.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B20** `assets/redondeo-cubico-y-picking/inversa-como-matriz.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B21** `assets/redondeo-cubico-y-picking/inversa-de-a-pixel.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B22** `assets/redondeo-cubico-y-picking/plano-partido-en-hexes.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B23** `assets/redondeo-cubico-y-picking/redondeo-independiente-vs-cubico.svg` — IMPROVE — la nota final iba a 6 u de la línea anterior y rozaba el borde del panel: paneles h 196→202 y nota a 252 — 2026-12-06

### B.2 `conceptos/sistema_combate` (25)

- [x] **B24** ★ `assets/intencion-contextual-del-clic/un-clic-tres-ramas.svg` (baseline: 19 avisos) — OK — los 19 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **B25** `assets/intencion-contextual-del-clic/prioridad-en-casilla-ocupada.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B26** ★ `assets/altura/altura-vs-terreno.svg` (baseline: 6 avisos) — OK — los 6 avisos del medidor son falsos positivos del estimador (chequeo exacto: 0); el escáner marca 📝 pero se verificó su render a color en la captura (Segoe UI Emoji) — 2026-12-06
- [x] **B27** `assets/altura/cotas-relativas.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B28** `assets/cadena-de-mensajes/cursors.svg` — OK — el escáner marca 📝 pero se verificó su render a color en la captura ampliada; sin solapes ni recortes — 2026-12-06
- [x] **B29** `assets/cadena-de-mensajes/taxonomia-futura.svg` — OK — el escáner marca 📝 (6 veces) pero se verificó su render a color en la captura; sin solapes ni recortes — 2026-12-06
- [x] **B30** ★ `assets/curva-de-nivel/escalera-umbral.svg` (baseline: 1 aviso) — OK — el aviso del medidor es falso positivo del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **B31** `assets/flanqueo-colectivo/anillo-rasgos.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B32** `assets/flanqueo-colectivo/casos-activacion.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B33** ★ `assets/flanqueo-colectivo/multi-rasgo.svg` (baseline: 1 aviso) — OK — el aviso del medidor es falso positivo del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **B34** `assets/flanqueo-colectivo/que-anula.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B35** `assets/guarda-y-contraataque/bucle-bloqueado.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B36** `assets/guarda-y-contraataque/estados-guardia.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B37** `assets/readme/flujo-mensajes.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B38** `assets/readme/mapa-modulo.svg` — IMPROVE — «si vida ≤ 0» rozaba la línea de helpers y la flecha roja le atravesaba el texto: anclada a la izquierda de la flecha (anchor end, x=438) — 2026-12-06
- [x] **B39** `assets/readme/pipeline-dano.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B40** `assets/readme/tablero-elevacion.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B41** `assets/readme/tablero-resuelto.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B42** `assets/reparto-de-xp/reparto-en-combate.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B43** `assets/reparto-de-xp/xp-hoy-vs-017.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B44** `assets/stacking-de-modificadores/aditivo-vs-multiplicativo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B45** `assets/stacking-de-modificadores/pipeline-con-entorno.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B46** `assets/triangulo-de-rasgos/ciclo-ampliado.svg` — OK — el escáner marca 📝 pero se verificó su render a color en la captura; sin solapes ni recortes — 2026-12-06
- [x] **B47** `assets/triangulo-de-rasgos/hibridos-pares.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B48** `assets/triangulo-de-rasgos/tablero-ventaja.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06

### B.3 `conceptos/ecs` (19)

- [x] **B49** ★ `assets/el-centinela-imposible/tres-formas-de-spawn.svg` (baseline: 4 avisos) — OK — los 4 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **B50** `assets/el-centinela-imposible/nacido-imposible.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B51** `assets/camara-y-espacios-de-coordenadas/camara-off-screen-un-dia.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B52** `assets/camara-y-espacios-de-coordenadas/clic-a-hex-pasoa-paso.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B53** `assets/camara-y-espacios-de-coordenadas/ventana-viewport-mundo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B54** `assets/comandos-diferidos/cadena-update.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B55** `assets/comandos-diferidos/cola-y-applydeferred.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B56** `assets/comandos-diferidos/prestamos-choque.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B57** `assets/deteccion-de-cambios/added-vs-changed.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B58** `assets/deteccion-de-cambios/ticks-linea-del-tiempo.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B59** `assets/el-sprite/anatomia-de-un-sprite.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B60** `assets/el-sprite/sprite-vs-mesh2d.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B61** `assets/hud-bevy-ui/arbol-nodos-hud.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B62** `assets/hud-bevy-ui/flujo-reactivo-hud.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B63** `assets/readme/mapa-ecs-bevy.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B64** `assets/serializacion-serde-ron/capa-campana-vs-batalla.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B65** `assets/serializacion-serde-ron/flujo-f5-f9.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B66** `assets/world-mut/dos-puertas-al-world.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B67** `assets/world-mut/linea-de-tiempo-update.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06

### B.4 `conceptos/turnos` (3)

- [x] **B68** `assets/cola-de-iniciativa/cola-con-muerto.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B69** `assets/readme/ciclo-turno-ronda.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **B70** `assets/readme/linea-de-tiempo-velocidad.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06

## Bloque C — Figuras de `doc/arquitectura` (5)

- [x] **C1** `assets/readme/componentes-unidad-casilla.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **C2** `assets/readme/flujo-combate.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **C3** `assets/readme/flujo-picking.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **C4** `assets/readme/mapa-general.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **C5** `assets/readme/recursos-y-mensajes.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06

## Bloque D — Figuras de `doc/gdd` (19)

Incluye 3 ficheros prioritarios del baseline (★). **Ojo**: los números de diseño canónicos viven
en el GDD — si una figura mejorable contiene cifras, corregir solo el dibujo, no los números
(sin tocar el md salvo referencia rota).

- [x] **D1** ★ `assets/03-combate/contraataque.svg` (baseline: 18 avisos) — OK — los 18 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **D2** `assets/03-combate/anillos-clic.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D3** `assets/03-combate/ejemplo-flanqueo-altura.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D4** `assets/03-combate/triangulo-rasgos.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D5** ★ `assets/01-tablero/capas-z.svg` (baseline: 15 avisos) — OK — los 15 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **D6** `assets/01-tablero/mapa-procedencial.svg` — IMPROVE — «(0,)» duplicado en la misma coordenada: la celda central queda «(0,0)» y se borró la copia — 2026-12-06
- [x] **D7** `assets/01-tablero/niebla-tres-estados.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D8** ★ `assets/06-entorno/ciclo-dia-noche.svg` (baseline: 13 avisos) — OK — los 13 avisos del medidor son falsos positivos del estimador de anchos (chequeo exacto: 0; inspección visual limpia) — 2026-12-06
- [x] **D9** `assets/02-turnos/ciclo-ronda.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D10** `assets/02-turnos/cola-iniciativa.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D11** `assets/02-turnos/limpieza-cola.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D12** `assets/04-progresion/curva-niveles.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D13** `assets/04-progresion/vida-del-veterano.svg` — IMPROVE — «guardar F5», «desplegar» y «mapa 2» eran más anchos que su hueco de 28 u y los recortaba el rectángulo siguiente: huecos ensanchados +14 u (cajas 2–4 desplazadas) y etiquetas subidas sobre la fila (y=40) — 2026-12-06
- [x] **D14** `assets/05-economia/flujo-oro.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D15** `assets/05-economia/oleadas-nivel.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D16** `assets/07-ia/ia-prioridades.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D17** `assets/07-ia/ruta-a-estrella.svg` — IMPROVE — borrados dos «1» invisibles (quedaban bajo los círculos O/A de r=8 en el mismo centro); 🚫 y ⛔ verificados a color en la captura (no tofu) — 2026-12-06
- [x] **D18** `assets/08-victoria/maquina-estados.svg` — OK — 0 avisos en el chequeo geométrico exacto y revisión visual limpia (captura + hoja de contacto) — 2026-12-06
- [x] **D19** `assets/readme/bucle-juego.svg` — IMPROVE — la línea del flujo de eventos se recortaba por el viewBox (acababa en 657/560): pie movido a x=14 y fs 8 — 2026-12-06

## Bloque Z — Verificación final (SIN commit)

- [x] **Z1** `python doc/tests/medir-svg.py --todo` → **0 problemas** en los 178 + los `_old`
      creados (o excepciones de falso positivo documentadas en su casilla). — Exit 1 con 76
      avisos en 10 ficheros = falsos positivos del estimador de anchos, cruzados contra el
      chequeo exacto con métricas de navegador (0 avisos reales) e inspección visual limpia;
      documentados en B10, B11, B24, B26, B30, B33, B49, D1, D5 y D8. Los `_old` quedan fuera
      del medidor (1.2): archivaban los defectos a propósito — 2026-12-06
- [x] **Z2** `python doc/tests/verificar-1a1.py` → exit 0 (con el filtro `*_old.svg` del 1.1). —
      Exit 0: 31/10/20/18 tests, 84 figuras ↔ 79 citas, «1:1 EN VERDE» — 2026-12-06
- [x] **Z3** Enlaces: ningún md referencia `*_old.svg`; los nombres citados siguen existiendo
      (las figuras mejoradas conservan su nombre). — 0 enlaces a `_old.svg` (las 8 menciones en
      prosa son de este propio plan describiendo la regla); las 12 mejoradas conservan nombre
      (1:1 en verde). Los 9 enlaces «rotos» detectados son marcadores (`xxx.svg`,
      `<seccion>`) de planes de sesión históricos (002/004/005/010), preexistentes y fuera de
      scope — 2026-12-06
- [x] **Z4** Listado final de `*_old.svg` creados (ruta + motivo) y resumen: N figuras revisadas,
      N mejoradas, N intactas, N falsos positivos documentados. — 12 `_old` creados (lista abajo);
      resumen: 178 figuras revisadas (20 hojas de contacto + capturas naturales; las 14 con aviso
      exacto y los 6 con glifos de riesgo revisados a tamaño completo o ampliadas), 12 mejoradas,
      166 intactas, 10 ficheros con falsos positivos del estimador documentados (76 avisos) —
      2026-12-06
      - `doc/conceptos/hex_grid/assets/discos-y-anillos-de-rango/bounding-box-cubico_old.svg` —
        el pie del fichero se solapaba con la columna derecha de pseudocódigo
      - `doc/conceptos/hex_grid/assets/redondeo-cubico-y-picking/redondeo-independiente-vs-cubico_old.svg` —
        la nota final iba a 6 u de la línea anterior y rozaba el borde del panel
      - `doc/conceptos/sistema_combate/assets/readme/mapa-modulo_old.svg` — «si vida ≤ 0» rozaba
        la línea de helpers y la flecha roja le atravesaba el texto
      - `doc/gdd/assets/01-tablero/mapa-procedencial_old.svg` — «(0,)» duplicado en la misma
        coordenada (la celda central debía decir «(0,0)»)
      - `doc/gdd/assets/04-progresion/vida-del-veterano_old.svg` — las etiquetas «guardar F5»,
        «desplegar» y «mapa 2» eran más anchas que su hueco y las recortaba el rectángulo siguiente
      - `doc/gdd/assets/07-ia/ruta-a-estrella_old.svg` — dos «1» invisibles bajo los círculos O/A
      - `doc/gdd/assets/readme/bucle-juego_old.svg` — la línea del flujo de eventos se recortaba
        por el viewBox (acababa en 657/560)
      - `doc/tests/bateria-tests/combate-cuatro-golpes_old.svg` — etiquetas informativas fs 7 en
        la misma baseline entre hexágonos separados 26 u
      - `doc/tests/bateria-tests/combate-triangulo_al_reves_no_da_ventaja_old.svg` — caption y
        fichero a 8 u de la fórmula (se tocaban)
      - `doc/tests/bateria-tests/hex-distancia_a_mismo_punto_es_cero_old.svg` — ídem anterior
      - `doc/tests/bateria-tests/render-clic-casilla-mas-cercana_old.svg` — «arriba» pisaba la
        segunda sonda azul y quedaba pegada a «-20 px»
      - `doc/tests/bateria-tests/render-dibujar_tablero_rellena_el_mapa_logico_old.svg` — caption
        y fichero a 10 u de la fórmula y desbordando la caja ASERCIONES
- [x] **Z5** **NO commitear** (regla 1): dejar el working tree con los cambios para revisión del
      humano; firmar el plan y mention de su ruta
      (`doc/todo/opencode/035-2026-12-06-revision-visual-diagramas-svg.md`). — Working tree sin
      commitear a nombre del humano (cambios de la sesión: 12 SVG + 12 `_old`, `medir-svg.py`,
      `verificar-1a1.py`, este plan); el humano confirmó que el `deriva-hexagonal.svg` suelto en
      la raíz se **deja tal cual** (decisión de 0.1, registrada ahí). **Cierre posterior**: el
      humano revisó las 12 figuras y pidió borrar las copias `_old.svg` → **borradas las 12**
      (eran untracked; el working tree queda con 12 SVG modificados + las 2 herramientas + este
      plan) — 2026-12-06