# 04 — Progresión y campaña

> Pasos de origen: 015 (guardado RON), 016 (despliegue de veteranos), 017 (niveles), 018 (rasgos por nivel), 004 (XP base), 028 (curación entre batallas)

Casi todo ✅: dependencia serde/ron, XP y niveles (004 + 017), desbloqueo de rasgos por nivel
(018) (`src/combat_system.rs`, planes 067 y 068), campaña persistente (015) y despliegue de
veteranos con fatiga (016) (`src/save_system.rs`, planes 065 y 066). Quedan 📝 la curación entre
batallas (028) y el ciclo tienda/victoria/mapas procedurales (05/08/01).

## 📈 XP y niveles (004 + 017) ✅

- XP: **+50** por eliminación (golpe de gracia), **+10** por impacto (004). ✅ `procesar_combate` (`src/combat_system.rs:110`).
- **Umbral de nivel: `100 × (nivel + 1)`** → 100 XP para nivel 1, 200 para nivel 2… El excedente se conserva; bucle `while` para subir varios niveles de un golpe. ✅ `Experiencia::xp_para_siguiente_nivel` (`src/combat_system.rs:66`) y el bucle de `procesar_subida_nivel` (`:323`).
- Mejoras **permanentes** por nivel (vida/daño/defensa): **héroes (15, 4, 2)**, **regulares (10, 3, 1)** — los héroes crecen más. ✅ `procesar_subida_nivel` (rama por `EconomiaUnidad.es_heroe`).
- **Curación táctica al subir**: `vida_actual += bono_vida + 10` («adrenalina en combate»), tope en vida máxima. ✅ `procesar_subida_nivel`.
- Todo reactivo por `Changed<Experiencia>`, evaluado en el mismo fotograma del golpe mortal; `EventoSubidaNivel` alimenta textos flotantes dorados (025). ✅ el gate `Changed<Experiencia>` y el `.after(procesar_combate)` en `main.rs` (plan 067) garantizan el mismo fotograma; 📝 el lector de `EventoSubidaNivel` (textos flotantes) es del 025 — deuda 15 del mapa de arquitectura.

![umbrales de nivel y fuentes de XP](assets/04-progresion/curva-niveles.svg)
- Teoría detallada del reparto (quién cobra qué en cada desenlace, el verdugo único): [concepto de reparto de XP](../conceptos/sistema_combate/reparto-de-xp.md) — ⚠️ ese concepto dice «sin código» para 017/018, pero ya están implementados (planes 067/068); sincronizar el concepto queda pendiente (fuera del alcance del plan 070).
- 📐 La **etiqueta visible** del nivel es decisión abierta: el predecesor usaba rangos con nombre (Recluta/Veterano/Élite) frente al número puro de 017 — ver [12-futuro.md](12-futuro.md) § Decisiones abiertas.

## 🎖️ Desbloqueo de rasgos por nivel (018) ✅

| Hito | Efecto |
|---|---|
| **Nivel 2** (todas las tropas) | segunda especialización según rasgo primario: `InfanteriaLigera → Anticaballeria`, `Distancia → Caballeria`, `Caballeria → InfanteriaLigera` |
| **Nivel 4** (solo héroes) | rasgo maestro `Caballeria` |

Sin duplicados (`contains` antes de `push`). ✅ `evaluar_desbloqueo_rasgos` (`src/combat_system.rs:384`, plan 068): el bucle `while` de `procesar_subida_nivel` la llama **una vez por nivel pasado** — el hito 2 vale para todas las tropas y el 4 solo para héroes; traza 🌟/👑 por rasgo aprendido. Con multi-rasgo: más aristas de ventaja (+25 % por par que cumpla) y el doble de posibilidades de activar el **Ataque Combinado** de flanqueo (ver 03). La arista Anticaballería→Caballería ya está codificada en `tiene_ventaja_rasgo` (ver 03).

## 💾 Campaña persistente (015) ✅

- Archivo único **`campana_guardad.ron`** en el directorio del juego (`save_system.rs:13`), texto pretty (`ron::ser::to_string_pretty`). *Desvío anotado (plan 065): el doc 015 y esta sección escribían `campana_guardada.ron`; el código fijó la forma corta.*
- **F5 = guardar, F9 = cargar** (eventos `EventoGuardarCampana`/`EventoCargarCampana` en `detectar_input_guardado`); el guardado automático de la victoria (08) **ya existe** ✅ — lo emite `verificar_fin_batalla` (`src/battle_end_system.rs`, plan 089) — y el F9 del cartel de derrota devuelve a `EnCombate`.
- Recurso `DatosCampana { nivel_mapa_actual, oro_tesoreria, reserva_veteranos }`; solo se serializan unidades con `bando_jugador == true`.
- `VeteranoGuardado`: nombre, es_heroe, vida actual/máxima, velocidad, daño, defensa, rango_ataque, **rasgos**, xp, nivel, **fatiga**.
- Nomenclatura automática: `«Comandante (Héroe)»` para el héroe, `«Veterano #N»` para el resto.
- Errores de archivo (ausente/corrupto) se avisan sin panicar (`tracing::error!`).

## 🛡️ Fatiga y despliegue (016) ✅

- Al guardar tras una batalla, cada veterano gana **`fatiga: 1`**.
- Al desplegar con fatiga >0: **`velocidad = (velocidad − 2).max(1)`** — llega algo más lento pero suele bastar para mantener iniciativa (ej.: Comandante 15→13 sigue por delante del Orco 12). ✅ `velocidad_efectiva` en `desplegar_desde_reserva` (`src/save_system.rs:181`, plan 066).
- Cadena de arranque garantizada (`.chain()`): escena → tablero → **desplegar_desde_reserva** → calcular_linea_de_tiempo → HUD (la iniciativa se calcula con los datos ya cargados).
- **Escuadra inicial** (partida nueva, oro **50**): Comandante (Héroe) 100 PV / vel 15 / daño 25 / def 10 / rango 1 / InfanteriaLigera + Arquero Recluta 60 PV / vel 10 / daño 15 / def 5 / rango 2 / Distancia. Mantenimiento: héroe **0**, regulares **10** (ver 05). ✅
- Las tropas del jugador **vienen siempre de la reserva**: `configurar_escena` solo pone cámara y enemigos. ✅
- Despliegue 3×3: casillas `(0,1) (0,2) (−1,2)`; 📝 en mapas procedurales, las 5 aliadas seguras (ver 01). Si hay más veteranos que casillas, se recorta con aviso. Queda para el 016 la **selección** de despliegue por el jugador (hoy zonas y orden van fijados).

![un veterano viaja entre batallas: fatiga, heridas y niveles](assets/04-progresion/vida-del-veterano.svg)

## 🔗 Con la economía y el ciclo de mapas

- Los niveles, rasgos y heridas viajan entre batallas ✅; 📝 la tienda (05) amplía la reserva; la victoria sube `nivel_mapa_actual` ✅ (`verificar_fin_batalla`, plan 089); 📝 que ese nivel **semille el siguiente mapa** es territorio del 028 (01/08).
- Curación entre batallas **+30 PV** (028, 📝) + curación por nivel (017, ✅): los veteranos nunca vuelven a tope — es a propósito.
- El máximo de escuadrón es **5 unidades** (05/029, 📝).
