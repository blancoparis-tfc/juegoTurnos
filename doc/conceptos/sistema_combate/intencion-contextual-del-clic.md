# La intención contextual del clic: un puntero, tres órdenes

> Concepto (pasos [007](../../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md) y [010](../../Parte1-Esqueleto/010-colisiones-bloqueo-unidades-y-combate-contextual.md)). Explica por qué en Hex Tactics un clic **no es una acción sino una pregunta al contexto** —qué hay en la casilla clicada decide la rama—, por qué la entrada se emite como mensaje de orden desacoplado y por qué la validación vive en el lado de las reglas. Las tablas de reglas y colores canónicos están en el [GDD 03 §El clic decide](../../gdd/03-combate.md) y el [GDD 02 §Movimiento](../../gdd/02-turnos.md); esta página explica el mecanismo.

## 1. Un clic, tres intenciones

El puntero llega como píxeles; el [picking](../hex_grid/redondeo-cubico-y-picking.md) lo convierte en una coordenada cúbica. A partir de ahí, la **misma coordenada** significa cosas distintas según lo que haya en ella:

| Contenido de la casilla destino | Intención | Qué se emite / qué pasa |
|---|---|---|
| Fuera del tablero (`TableroTactico` no la contiene) | ninguna | el clic se descarta; la unidad no se mueve «al vacío» |
| Casilla **libre** | mover | `EventoOrdenMovimiento { destino }` (007), sujeto a las reglas |
| Casilla con **aliado** | bloqueo físico | no se emite orden: no gasta PA, no mueve — muro amigo (010) |
| Casilla con **enemigo** | atacar | `EventoAtaque { atacante, defensor }` (010), si está en rango |

![árbol de decisión: clic → picking → ¿existe? → ¿unidad? → bando, con las tres salidas](assets/intencion-contextual-del-clic/un-clic-tres-ramas.svg)

El orden de las preguntas no es decorativo: primero **existencia** (el tablero es un `HashMap` irregular tras 022 — hay coordenadas que no son casilla), luego **distancia** (todo interaction es con vecinas, paso a paso), luego **contenido** (qué hay), y por último **bando** (de quién). Invertirlo produce los bugs clásicos: clicar el vacío cerca de un borde mueve la unidad a una casilla inexistente, o clicar un aliado gasta PA antes de descubrir que estaba bloqueado.

![la misma casilla clicada con aliado (bloqueo) y con enemigo (ataque), sobre un tablero hexagonal](assets/intencion-contextual-del-clic/prioridad-en-casilla-ocupada.svg)

La UX acompaña la decisión antes del clic: `actualizar_indicadores_rango` (008/010) pinta anillos **cian** sobre las casillas libres alcanzables, **rojos** sobre enemigos atacables y **nada** sobre aliadas ocupadas — el jugador ve las tres ramas sin pulsar (diagrama canónico en el GDD 03, `assets/03-combate/anillos-clic.svg`).

## 2. Por qué la entrada emite un mensaje, no ejecuta

`detectar_clic_tablero` no mueve ni daña: **emite la intención** (`EventoOrdenMovimiento`, `EventoAtaque`) y se va. Es el patrón decisión/resolución de [cadena-de-mensajes.md](cadena-de-mensajes.md) aplicado a la entrada; las razones concretas:

- **La entrada no conoce las reglas.** Para saber si el clic puede moverse hace falta `TableroTactico`, `ColaIniciativa`, `PuntosAccion`, `PerfilCombate`… El sistema de entrada tomar prestados media docena de recursos solo para descubrir que el clic era inválido. Como mensaje, el lado de reglas —que ya tiene esos préstamos— decide.
- **La misma orden puede venir de otro sitio.** La IA (023) «clica» casillas todo el tiempo: si el clic llamara a las reglas directamente, habría que duplicarlas para la IA. Emite `EventoAtaque`/`EventoOrdenMovimiento` y obtiene la validación gratis — una de las razones por las que el GDD dice que la IA consume el mismo ciclo.
- **Un turno solo lo gobierna la unidad activa.** El sistema de reglas verifica que la orden llega a `cola.orden_unidades[indice_actual]` (ver [cola-de-iniciativa.md](../turnos/cola-de-iniciativa.md)); el ratón no puede actuar por una unidad que no tiene el turno porque ni siquiera ve la cola.

## 3. La validación triple: si algo falla, no se gasta nada

La rama de movimiento aplica, en orden y **antes de tocar estado** (GDD 02 §Movimiento, código en 007):

1. la casilla **existe** en `TableroTactico` — por eso el tablero pasó a ser `Resource` con `HashMap` en 007 (006 solo sabía proyectar píxeles);
2. está a distancia **exacta 1** (`distancia_a` — métrica cúbica, ver [readme de hex_grid](../hex_grid/readme.md); 020 la ampliará a rutas A* de un clic);
3. la unidad activa tiene **≥ 1 PA**.

La rama de ataque es análoga con sus propias reglas (rango `rango_ataque`, unidad enemiga viva — GDD 03). Lo importante no son las cifras sino la **invariante de orden**: validar todo → luego mutar. Un fallo de la regla 3 no debe haber movido ya a la unidad; un clic a distancia 5 no debe haber gastado PA «en el intento». El código de 007/010 es lineal en ese estilo: cada `if` que falla emite su traza (`tracing::info!`/`println!` del paso) y sale **sin tocar** `PosicionHex` ni `PuntosAccion`.

## 4. Dónde encaja cada pieza (hoy y al cerrar los pasos)

- Hoy en el código: `detectar_clic_tablero` convierte y publica; `sistema_movimiento_tactico` valida las reglas del 007. La rama aliado/enemigo del 010 está **especificada** (010 y GDD 03) y pendiente de registrar junto con el resto del Update (prioridad del TODO).
- El 010 añade además el detalle de que la casilla ocupada no es «inválida»: es un **tercer resultado**, con su propia semántica (el bloqueo no consume nada *y* comunica: sin anillo sobre el aliado).
- La futura «habilidad» (`H`, 031) y el 021 (previsualización de ruta) amplían el menú de intenciones: el patrón no cambia — más tipos de orden como mensajes, la misma puerta de validación.

## Relacionado

- Reglas canónicas de las ramas y colores: [GDD 03 §El clic decide](../../gdd/03-combate.md); validación del movimiento: [GDD 02 §Movimiento y validación](../../gdd/02-turnos.md).
- Píxel → hex antes de este documento: [redondeo-cubico-y-picking.md](../hex_grid/redondeo-cubico-y-picking.md) y [camara-y-espacios-de-coordenadas.md](../ecs/camara-y-espacios-de-coordenadas.md).
- El patrón mensaje que lo sostiene: [cadena-de-mensajes.md](cadena-de-mensajes.md); quién tiene el turno: [cola-de-iniciativa.md](../turnos/cola-de-iniciativa.md).
- Pasos de origen: [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) (picking), [007](../../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md) (orden de movimiento y triple validación), [010](../../Parte1-Esqueleto/010-colisiones-bloqueo-unidades-y-combate-contextual.md) (bloqueo y ataque contextual).
