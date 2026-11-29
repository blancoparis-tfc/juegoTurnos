# 016 — Verificación visual de los SVG y fusión de la documentación de tests

Sesión de cierre del paso 004: comprobar que los diagramas de la batería de combate se ven bien en Zed y dejar **una sola** ficha de la batería de tests.

## Hecho

- [x] Confirmar que `mod tests` ya no está duplicado en `src/combat_system.rs` → el error `E0428` era un diagnóstico obsoleto de rust-analyzer; `cargo test`: **42/42 en verde** — 2026-11-29
- [x] Arreglar `doc/tests/bateria-tests/combate-andamiaje.svg`: `&app` sin escapar rompía el XML (Zed no lo renderizaba) y 6 líneas desbordaban su caja o salían del lienzo → reescrito con cajas de 310/284 px y cuerpo a 10 px — 2026-11-29
- [x] Arreglar `doc/tests/bateria-tests/combate-escenario-dorado.svg`: pie 70 px más ancho que el lienzo, etiqueta de los hexes fuera por la izquierda y bloque de cálculo rozando el pie → pie en dos líneas, lienzo 460×300 — 2026-11-29
- [x] Añadir `doc/tests/medir-svg.py`: estima el ancho de cada `<text>` (respeta `text-anchor` y los `translate()` de los `<g>`) y avisa de desbordes de página/caja y de solapes entre textos. Estimador, no renderizador: peca de conservador (~5 %) — 2026-11-29
- [x] Fusionar en `doc/tests/bateria-tests-combat-system.md` lo único que aportaba el plan antiguo: tabla de piezas no negociables del andamiaje, aviso de los 6 componentes de `spawn_unidad`, sección «La muerte: dos sistemas, un frame» y 4 decisiones de andamiaje — 2026-11-29
- [x] Borrar `doc/tests/bateria-tests-combate.md` (plan previo obsoleto, con los números antiguos: def 10 y −21 de vida). Nadie lo enlazaba — 2026-11-29
- [x] Enlace roto de paso: `doc/tests/bateria-tests-hex-grid.md` apuntaba a `vecinos-seis-casillas-distintas.svg` sin el prefijo `bateria-tests/` — 2026-11-29
- [x] Verificar contra la fuente de `bevy_ecs-0.20.1` la fila de `add_message`: `World::write_message` devuelve `Option<MessageId<M>>` y `None` si el mensaje no está registrado (loguea un error pidiendo `add_message`) — 2026-11-29

## Pendiente (no bloquea el paso 004)

- [ ] Ojo visual en la preview de Zed de los dos SVG reescritos (el script no renderiza, solo mide)
- [ ] Pies de figura con posible desborde en diagramas ya aprobados: `combate-anillo-mundo.svg` (589/560), `direcciones-opuestas-d-y-d3.svg` (484/460), `vecino-ida-y-vuelta-tres-iteraciones.svg` (470/440)
- [ ] `combate-anillo-mundo.svg` escribe «Caballería» en las etiquetas mientras el código usa `Cabelleria`; unificar el identificador (enum + `match` + tests + docs) cuando se decida
- [ ] `doc/tests/medir-svg.py` es herramienta auxiliar: decidir si se queda en el repo o se referencia desde la sección «Documentación visual» de `AGENTES.md`
- [ ] `TODO.md` sigue diciendo «20/20 en verde» en su última línea; ahora son 42
