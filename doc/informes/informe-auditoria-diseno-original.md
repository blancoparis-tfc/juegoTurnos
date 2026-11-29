# Informe de auditoría — Documento de diseño original ↔ guía de 47 pasos ↔ `doc/gdd/`

**Fecha:** 2026-11-29 · **Plan:** [`doc/todo/opencode/008-2026-11-29-auditoria-cobertura-diseno-original.md`](../todo/opencode/008-2026-11-29-auditoria-cobertura-diseno-original.md)

**Qué se audita:** `doc/diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md` (14 secciones, ~62 mecánicas atómicas) frente a `doc/Parte1`–`Parte5` (47 pasos) y al GDD vivo `doc/gdd/`. Método: inventario atómico del original + búsqueda de cada término en los tres corpus (grep con revisión de contexto, falsos positivos descartados) + fichas de extracción completas de los 47 pasos (plan 007).

**Resumen ejecutivo:**

| Veredicto del original | Mecánicas |
|---|---:|
| ✅ Cubierta idéntica o equivalente por los pasos | ~17 |
| 🔶 En ambos, pero con regla/números distintos (variante) | 10 |
| ❌ Ausente de los 47 pasos | 17 |
| ➕ Cosas que la guía añade sin base en el original | 14 |
| 🕳️ Huecos detectados en el propio `doc/gdd/` | 5 |

La guía **simplificó y numericizó** el original (casi todo lo compartido gana cifras exactas) y **abandonó en bloque** la capa estratégica/territorial (captura de casas, ZoC, fábricas, overworld, economía anti-bola-de-nieve). El original jamás menciona minimapa, cámara, audio, contraataque, tienda ni sprites animados: eso es invención de la guía.

---

## A. En el original y NO contemplado en los pasos

| # | Mecánica (sección del original) | Detalle original | ¿En `doc/gdd/`? |
|---|---|---|---|
| A1 | **Captura/control territorial de casas** (§1, §4) | las casas se *capturan* y solo dan Dinero bajo tu control | ❌ no — el GDD solo conoce la casa como renta fija (05) |
| A2 | **Zonas de Control (ZoC)** (§2, §12) | entrar junto a un enemigo de Melee detiene el movimiento | 💡 catalogada en 12-futuro |
| A3 | **Línea de visión (LoS)** (§2, §7, §14) | montañas/bosques bloquean proyectiles, salvo atacando desde Colina | 💡 catalogada en 12-futuro (la niebla 043 NO es oclusión) |
| A4 | **Emboscadas en bosque** (§3) | enemigos en bosque invisibles hasta casilla vecina | 💡 catalogada en 12-futuro |
| A5 | **Hambruna con penalización** (§4) | bancarrota → **−50 % daño y velocidad** | 🕳️ GDD 12 la lista como decisión, pero el 003 real solo fuerza oro a 0 |
| A6 | **Producción con tiempo** (§4) | Bases/Fábricas, X turnos de construcción, entra al final de la cola | 💡 catalogada en 12-futuro |
| A7 | **Anti-bola-de-nieve** (§4.1) | mantenimiento progresivo (+5 %/unidad >5), impuesto de suministro (−40 % casas lejanas), chatarra + iniciativa vengativa | 💡 catalogada en 12-futuro (004 solo insinúa «chatarra/moral» como idea futura) |
| A8 | **Aura de Mando del héroe** (§5, §7) | +10 % daño/defensa a las 6 vecinas; de noche ilumina (anula penalización ambiental) | 💡 catalogada en 12-futuro |
| A9 | **Héroes sin permadeath** (§5) | caen → **Heridos**, no desplegables en el siguiente mapa | 💡 catalogada en 12-futuro (004 insinúa «lista de Heridos») |
| A10 | **Curación de campaña pagada** (§5) | Puntos de Suministro Médicos: volver al 100 % cuesta Dinero | 💡 catalogada en 12-futuro |
| A11 | **Rasgo Nocturno** (§7) | ignora la penalización nocturna de rango y gana +15 % evasión/daño | 🕳️ NO está ni como 💡 en el GDD |
| A12 | **Clima completo** (§7) | Nieve (hiela el agua → paso 1 PA), Lluvia intensa (llanura→pantano), Tormenta de arena | 💡 parcial en 12-futuro (nieve/pantanos); 014 solo tiene Despejado/Lluvia/Niebla y **ningún disparador** |
| A13 | **Overworld de campaña** (§8) | gestión entre misiones con rutas ramificadas | 💡 catalogada en 12-futuro |
| A14 | **Objetivos de mapa variables** (§8) | Asedio (70 % casas · 3 rondas), Escolta/extracción del héroe, Supervivencia 10 rondas | 🕳️ GDD 12 solo dice «objetivos tácticos» genérico, sin los tres diseños |
| A15 | **Estado de Guardia / Overwatch** (§12) | gastar los 2 PA en ataque reactivo contra quien viole sector/ZoC | 💡 catalogada en 12-futuro (y `EstadoGuardia` existe en `game_systems.rs` como componente huérfano) |
| A16 | **Anti-softlock** (§13) | escaramuzas de suministros procedurales infinitas | 💡 catalogada en 12-futuro |
| A17 | **Licenciar tropas** (§13) | desmantelar veteranos por Dinero/Puntos Médicos | 💡 catalogada en 12-futuro |

*(La previsualización determinista de combate y los overlays G/V/E también son ausentes de los pasos; se listan en A/B por tener parentesco con 021 — ver B8/B9.)*

## B. Diferencias — en ambos, regla distinta

| # | Concepto | Original | Guía (paso) | Comentario |
|---|---|---|---|---|
| B1 | Coste de movimiento | varía **con la noche**: bosque 1→2, montaña 2→3 | varía **con clima/terreno**: bosque 2 (3 con lluvia), montaña 2 (020) | modelos incompatibles; elegir uno |
| B2 | Rango nocturno | «reducción de 1 o 2 hexágonos» | **fijo a rango 1** de noche/niebla (014) | la guía es más dura |
| B3 | Fatiga | castigo tras **3 mapas seguidos** | `fatiga: 1` por guardado → velocidad **−2** al desplegar (015/016) | la guía rodó una versión simple |
| B4 | Rangos de veteranía | nombres: Recluta (1) / Veterano (2) / Élite (3) | nivel numérico desde 0, umbral `100×(nivel+1)`, rasgos en 2/4 (017/018) | falta decisión de nomenclatura (el `.ron` dice «Veterano #N») |
| B5 | Efecto de la lluvia | duplica coste de llanuras (pantano), frena pesadas | −20 % daño a distancia y bosque 3 PA (014/020) | efectos sin relación |
| B6 | Casa como defensa | Infantería Ligera **guarnecida en casa +20 % defensa** | casa solo da renta; cobertura es bosque +5/montaña +8/agua −3 (014) | arista abandonada |
| B7 | Reclutamiento | Bases/Fábricas con **tiempo de construcción** | **tienda instantánea** en la pantalla de Victoria, teclas 1/2/3 (029) | la guía cambió economía de mapa por economía de campaña |
| B8 | Previsualización | daño estimado propio + de contraataque + aviso de Ataque Combinado | solo **ruta** A* verde/naranja (021) | ironía: la guía tiene la mecánica de contraataque pero no su previsualización |
| B9 | Visión | estadística por unidad `Vision: U` | radio **fijo** 3/2 por día/noche +1 explorador (043) | la guía ancló la variable del original |
| B10 | Arte | «figuras de juego de mesa», **fichas estáticas**, marcos/medallas por código, minimalismo | ilustración hand-painted *Into the Breach*/*FE Heroes*, **sprites animados**, desplazamiento suave, barras de vida (039–042, 026) | dirección de arte divergente; la guía es la vigente (041) |

## C. Cosas a más — en guía/GDD, ausentes del original

| # | Aporte de la guía | Paso(s) | Nota |
|---|---|---|---|
| C1 | **Contraataque** (×0.75, sin PA, cadena 1, inmunidad a distancia) | 012 | el original solo usa la palabra una vez, en la UX de previsualización |
| C2 | **Mapas procedurales por semilla** `(nivel+1)×1042` | 022 | el original solo menciona «procedural» para escaramuzas de emergencia |
| C3 | **Ciclo ambiental numerado** (noche en ronda 4, amanecer 7) | 014 | el original no fija ciclo |
| C4 | **Tienda entre batallas** con catálogo/precios (60/80/40) | 029 | sustituye a fábricas |
| C5 | **Oleadas enemigas escaladas** (tabla nivel 1–3+, máx 4) | 030 | el original describe IA, no oleadas |
| C6 | **Habilidades definidas** `H`: Vendaje +25 / Flecha Perforante +12 puro, 2 PA | 031 | el original solo menciona «usar habilidades» genérico |
| C7 | **Rasgos por nivel** (2: especialización; 4 héroe: maestría; `Anticaballeria`) | 018 | el original solo insinúa «mejoras avanzadas» híbridas |
| C8 | **Minimapa completo** (celda 7.5, clic-cámara, encuadre, progreso +50 Oro) | 044–047 | cero menciones en el original |
| C9 | **Cámara** WASD/rueda con zoom acotado 0.45–2.50 | 024 | cero menciones |
| C10 | **Sistema de audio** (SFX por evento, música LOOP, mute M, fades) | 033–036 | cero menciones |
| C11 | **Feedback de combate** (números flotantes, barras de vida semáforo) | 025–026 | el original proponía iconos/medallas estáticas |
| C12 | **XP y niveles numerados** (+50/+10, umbral 100×(nivel+1), bonos 15/4/2 y 10/3/1) | 004/017 | el original: «gran bono por last-hit», sin cifras |
| C13 | **Anillos cian/rojos y hover cacheado** | 008/010/021 | el original no describe UX de tablero |
| C14 | **Guardado concreto** F5/F9 `campana_guardada.ron` con fatiga y nomenclatura | 015/016 | el original solo dice «ficheros de salvado serde+ron» |

## D. Huecos del propio `doc/gdd/` (correcciones propuestas, no aplicadas)

1. **A11 Rasgo Nocturno** no está registrado ni como 💡 en `12-futuro.md`.
2. **A14 Objetivos variables**: `12-futuro.md` cita «objetivos tácticos» genérico; faltan los tres diseños concretos del original (asedio/escolta/supervivencia con sus números).
3. **B4 Nomenclatura de rangos** (Recluta/Veterano/Élite vs niveles numéricos): no figura como decisión abierta en ninguna sección.
4. **B10 Dirección de arte predecesora** (figuras de mesa, fichas estáticas, minimalismo): `10-arte-y-audio.md` y la tabla de predecesores del `readme.md` no recogen esta divergencia estética.
5. **B9 Visión por unidad** (`Vision: U` como estadística): `01-tablero-y-mundo.md` registra el radio fijo pero no la variante como 💡 futura.

## E. Decisiones abiertas que esta auditoría pone sobre la mesa

1. **¿Capa estratégica?** Captura de casas, ZoC, overworld y anti-bola-de-nieve son el gran bloque abandonado. Decidir si se retoma (requiere pasos nuevos) o se archiva en `12-futuro.md` como fuera de alcance permanente.
2. **Modelo de movimiento/noche/clima** (B1/B2/B5): la guía (costes por terreno+clima, rango nocturno fijo) o la matriz por noche del original. Recomendar consolidar la guía y cerrar el original en ese punto.
3. **Hambruna −50 %** (A5): el código de 003 queda a medias; fijar el número en el GDD al implementar el paso 009+.
4. **Guardia/overwatch** (A15): `EstadoGuardia` ya existe en el código sin uso — decide si el paso que lo consume entra en roadmap o se elimina el componente.
5. **Arte** (B10): confirmar que 041 (hand-painted, animado) sustituye oficialmente al estilo «figuras de mesa» del original.
6. **Previsualización de combate** (B8): si se implementa alguna vez, necesita pasos propios (el original la pedía antes que la propia mecánica de contraataque).

---

*Auditoría de solo lectura. No se modificaron `doc/gdd/`, los pasos, el original ni el código. Ejecutada desde el plan 008; fichas base en el plan 007.*
