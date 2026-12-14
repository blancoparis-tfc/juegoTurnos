# 09 — Interfaz, indicadores y controles

> Pasos de origen: 008 (anillos cian), 010/013 (anillos rojos), 021 (previsualización de ruta), 024 (cámara), 019 (HUD superior/unidad), 032 (HUD inferior dinámico), 044–047 (minimapa, en 01)

Todo 📝 salvo la ventana básica ✅, los anillos de rango (008/010/013 ✅ —
`actualizar_indicadores_rango` en `src/render_system.rs`) y el HUD del 019 (barra superior +
ficha de unidad, plan 069) ✅ (`src/ui_system.rs`); el 032 sigue 📝.

## 🎮 Controles objetivo (contrato final)

| Entrada | Acción |
|---|---|
| **Clic izquierdo** (casilla) | mover (cian) / atacar (rojo) / nada en aliado (bloqueo) |
| **Espacio** | terminar el turno actual |
| **H** | habilidad especial de la unidad activa (2 PA) |
| **WASD / flechas** | panear cámara (550 px/s × zoom, normalizado en diagonal) |
| **Rueda** | zoom ortográfico, acotado **0.45 – 2.50** (rueda línea ×0.12, pixel ×0.002) |
| **C** | recentrar cámara en (0,0) — solo traslación, la escala del zoom se conserva (doc 024 «Centrado Rápido», planes 082/083) |
| **Clic/arrastre en minimapa** | centrar/panear cámara; nunca ordena tropas |
| **1 / 2 / 3** | tienda solo en pantalla de Victoria (ver 05) |
| **Enter** | siguiente mapa tras victoria (ver 08) |
| **F5 / F9** | guardar / cargar campaña (ver 04) |
| **M** | mute de música sin reiniciar pista (ver 10) |

La cámara no rompe el picking: clics y previsualización usan `viewport_to_world_2d`, exactos a cualquier zoom.

**Cámara implementada** (doc 024, planes 082/083): `mover_camara_teclado` (paneo WASD/flechas a
550 px/s × escala, `normalize()` en diagonal, `C` recentra a (0,0)) y `zoom_camara_raton`
(rueda Line ×0.12 / Pixel ×0.002, clamp 0.45–2.50) en `src/camera_system.rs`, cableadas en el
`Update` de `main.rs`. 19 tests en [`bateria-tests-camera-system.md`](../tests/bateria-tests-camera-system.md).

## 🔵 Indicadores del turno

- **Anillos cian de movimiento** (008) ✅: `Annulus` radio interior 65 % / exterior 82 % de `RADIO_HEXAGONO`, color `srgba(0.1,0.85,0.95,0.55)`, Z = **5.0**; solo en vecinas que existen en el tablero; **cero anillos con 0 PA**. Totalmente reactivos: se redibujan solo al cambiar posición, PA o unidad activa (cero CPU en turnos de pensamiento). Implementado en `actualizar_indicadores_rango` (`src/render_system.rs:189`).
- **Anillos rojos de ataque** (010/013) ✅: el mismo marcador sobre enemigos dentro del alcance (adyacentes para cuerpo a cuerpo, `obtener_casillas_en_rango(rango_ataque)` para arqueros), rojo `srgba(0.95,0.2,0.2,0.70)`. Mismo sistema `actualizar_indicadores_rango`; el alcance efectivo lo acota el entorno (Noche/Niebla → 1, ver 06).
- **Previsualización de ruta A*** (021) 📝: puntos bajo el cursor en Z = **6.0** (radio paso 0.18, meta 0.28): **verde** si la paga, **naranja** si existe pero no le alcanzan los PA; nada de ruta en turnos de IA ni sobre la propia unidad; recálculo solo al cambiar de hexágono (cache `HexagonHoverActual`).

## 📊 HUD (019 ✅ + 032 📝)

Dos capas reactivas (`tesoreria.is_changed()`, `entorno.is_changed()`, cola activa):

- **Barra superior** (019 ✅, plan 069): `Oro: 50 | Ronda: 1 | Momento: Dia | Clima: Despejado | [Espacio] Fin Turno [F5] Guardar` — texto dorado `srgb(0.95,0.85,0.45)` sobre `srgba(0.08,0.10,0.14,0.85)`, fuente 18, padding 16, radio 8. Implementada en `configurar_hud_tactico` / `actualizar_hud_tactico` (`src/ui_system.rs`), con el formato exacto fijado por la batería de `ui_system`.
- **Panel de unidad inferior** (019 ✅, plan 069): ficha de la unidad en turno — bando ALIADO/ENEMIGO, nivel y `xp/umbral`, PV, PA, ataque, defensa, alcance y rasgos (ancho máx. 420 px, fuente 16). **Nota de desviación**: el 019 se implementó como **panel-ficha único** (un `Text` con la ficha completa), no como la barra inferior en dos columnas del 032; la barra en dos columnas sigue 📝.
- **Barra inferior en dos columnas** (032, sigue 📝; alto 54 px): stats compactas a la izquierda (`[ALIADO] Nivel 1 | Vida: 100/100 | PA: 2/2 | Ataque: 25`, fuente 17) y **controles contextuales** a la derecha (fuente 14, gris `srgb(0.75,0.82,0.90)`): muestra la habilidad real disponible (`[H] Flecha Perforante (2 PA)` / `[H] Vendaje de Campo (2 PA)`) y, en turnos de IA, «🤖 Turno de la IA enemiga... | [WASD/Rueda] Cámara» para explicar por qué los clics no hacen nada.

## 🪜 Reglas de legibilidad (transversales)

- Los enemigos ocultos por niebla desaparecen de mundo y minimapa a la vez (043/044) — la UI nunca revela información que el tablero oculta.
- El minimapa y el HUD no comen clics del tablero: `detectar_clic_tablero` aborta si el cursor está sobre UI (046).
- Textos flotantes (Z 20) siempre por encima de fichas (10), indicadores (5/6) y terreno (0): jerarquía Z canónica en 01.
