# Batería de tests de `map_generator.rs`

Explicación de los 5 tests unitarios del módulo `map_generator::tests` (en `src/map_generator.rs`). Cubren la función pública `generar_mapa_procedural`: el generador de tableros hexagonales con biomas orgánicos por ondas sinusoidales (paso [022](../Parte2-motor-ia/022-generacion-procedural-mapas.md)), que traduce un valor continuo `valor_bioma` en `TipoTerreno` con los umbrales del [GDD 01](../gdd/01-tablero-y-mundo.md) y fuerza Llanura en las 9 zonas de despliegue.

> El diagrama de referencia del mapa procedural de nivel 1 (semilla 1042, radio 4, 61 hexágonos) ya vive en el GDD: [mapa-procedencial.svg](../gdd/assets/01-tablero/mapa-procedencial.svg). Aquí no se redibuja la teoría: cada figura dibuja **la aserción de su test** (el mapa real que produce la fórmula con las cifras del test).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test map_generator::tests   # toda la batería (5 tests)
cargo test el_mismo_genera        # un test concreto
```

No montan `App` ni `MinimalPlugins`: el módulo es puro (sin ECS, sin `tracing` activo en test), así que las llamadas son directas.

## Decisiones de diseño

- **Las cifras canónicas viven en el GDD 01**, no en los tests: el test `el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd` las *clava* (21 Llanura / 21 Bosque / 13 Montaña / 6 Agua) como contrato; si alguien cambia fórmulas, fases o umbrales, el test rompe en rojo y obliga a sincronizar GDD y código.
- **Las 9 zonas seguras del GDD** están en un `const ZONAS_GDD` del módulo de tests (aliadas y enemigas); se reutilizan en todos los tests para que el contrato sea el mismo en toda la batería.
- **Semilla 0 como peor caso** en el test de zonas seguras: con fases en cero la onda pintaría cualquier cosa menos Llanura en varios hexes, así que el test solo pasa si el `continue` de las zonas seguras gana a la onda.
- **Mapas pequeños en las figuras** (radio 2, 19 casillas) para legibilidad; el test del reparto usa el radio 4 real y la figura lo acompaña con un reparto por barras.
- El generador **no produce Casa**: solo los cuatro biomas del disco procedural (Llanura/Bosque/Montaña/Agua). La casa es terreno de campaña (renta, economía), no de oleaje — ver «Qué NO cubre».

## Bloque 1 — Contrato del generador procedural

Cinco tests que fijan el contrato completo de `generar_mapa_procedural`: determinismo, variedad por semilla, despliegue garantizado, recuento por radio y el reparto canónico del GDD.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_mismo_genera_el_mismo_mapa` | Dos llamadas con la misma semilla (1042) devuelven `HashMap` iguales | El generador es puro (sin azar ni reloj): la campaña depende de esto — nivel → semilla → topografía determinista. | [mapgen-el_mismo_genera_el_mismo_mapa.svg](bateria-tests/mapgen-el_mismo_genera_el_mismo_mapa.svg) |
| `semillas_distintas_generan_mapas_distintos` | Semilla 1042 y 3126 dan mapas distintos | La semilla desplaza las fases de las ondas; si dos niveles dieran el mismo mapa, la semilla no haría nada. | [mapgen-semillas_distintas_generan_mapas_distintos.svg](bateria-tests/mapgen-semillas_distintas_generan_mapas_distintos.svg) |
| `las_zonas_seguras_siempre_tienen_llanura` | Las 9 coordenadas del GDD quedan en `Some(Llanura)` incluso con semilla 0 | El despliegue de tropas nace sobre terreno transitable (1 PA); cualquier otro bioma ahí rompería la partida. | [mapgen-las_zonas_seguras_siempre_tienen_llanura.svg](bateria-tests/mapgen-las_zonas_seguras_siempre_tienen_llanura.svg) |
| `radio_cuatro_tiene_61_casillas_y_radio_tres_37` | `len()` = 61 con radio 4 y 37 con radio 3 | El disco hexagonal de radio N tiene 3N² + 3N + 1 casillas; el generador recorre `obtener_casillas_en_rango` + el centro sin duplicar ni perder. | [mapgen-radio_cuatro_tiene_61_casillas_y_radio_tres_37.svg](bateria-tests/mapgen-radio_cuatro_tiene_61_casillas_y_radio_tres_37.svg) |
| `el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd` | Reparto (21, 21, 13, 6) con semilla 1042, radio 4 | Contrato textual con el GDD 01: fórmulas, fases y umbrales cambiados → el test rompe y obliga a sincronizar. | [mapgen-el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd.svg](bateria-tests/mapgen-el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd.svg) |

![La misma semilla genera el mismo mapa](bateria-tests/mapgen-el_mismo_genera_el_mismo_mapa.svg)

*`el_mismo_genera_el_mismo_mapa`: dos tableros idénticas con la semilla 1042 — el generador es puro, la semilla lo es todo.*

![Semillas distintas, mapas distintos](bateria-tests/mapgen-semillas_distintas_generan_mapas_distintos.svg)

*`semillas_distintas_generan_mapas_distintos`: la semilla 3126 desplaza las fases y redefine la topografía; el progreso de campaña cambia el terreno.*

![Las zonas seguras siempre en Llanura](bateria-tests/mapgen-las_zonas_seguras_siempre_tienen_llanura.svg)

*`las_zonas_seguras_siempre_tienen_llanura`: las 9 zonas del GDD (borde cian) fuerzan Llanura pase lo que pase la onda — aquí con semilla 0, el peor caso.*

![Radio 4 → 61 casillas, radio 3 → 37](bateria-tests/mapgen-radio_cuatro_tiene_61_casillas_y_radio_tres_37.svg)

*`radio_cuatro_tiene_61_casillas_y_radio_tres_37`: el disco radio 4 completo (61) con el disco interior radio 3 remarcado (37).*

![El reparto del mapa de nivel 1 es el del GDD](bateria-tests/mapgen-el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd.svg)

*`el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd`: el mapa real de nivel 1 (semilla 1042) con su reparto por barras clavado a las cifras del GDD 01.*

## Qué NO cubre todavía

- **Integración ECS**: el generador aún no está cableado en `dibujar_tablero_inicial` (tarea V del paso 022); el aviso `dead_code` de `generar_mapa_procedural` queda a propósito hasta entonces. Cuando se cableé, hará falta un test de integración (`App` con `MinimalPlugins`) que compruebe que `TableroTactico.casillas` se rellena con el mapa procedural.
- **Mapas irregulares y conectividad**: el generador solo produce el disco completo de radio N; no hay generación con bordes recortados ni tests de que el mapa sea atravesable de lado a lado rodeando el agua (eso toca `pathfinding_system` y su batería).
- **Casa y otros terrenos de campaña**: el oleaje no genera `Casa` (ni otros terrenos futuros); su renta y efectos viven en economía/combate, no en el generador.
- **Rango de semillas**: las fases solo usan los dos primeros miles de la semilla (`% 1000` y `/ 1000 % 1000`), así que semillas mayores de 2·10⁶ repiten patrón de fases; no está testeado ni fijado como contrato.

## Relación con el resto del proyecto

- [GDD 01](../gdd/01-tablero-y-mundo.md) — reglas de terreno (costes, coberturas) y las cifras canónicas del mapa de nivel 1 que esta batería clava.
- [Paso 022](../Parte2-motor-ia/022-generacion-procedural-mapas.md) — código de referencia del generador (fórmulas y umbrales); esta batería es su fotografía de tests.
- [Batería de `pathfinding_system`](bateria-tests-pathfinding-system.md) — consume el mapa: el Agua infranqueable del generador es el `None` de `obtener_coste_movimiento`.
- [Batería de `render_system`](bateria-tests-render-system.md) — pinta los biomas; sus colores de referencia (verde/naranja de ruta) son independientes del reparto.