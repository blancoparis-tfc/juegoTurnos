# 12 — Futuro (fuera de alcance)

> Pasos de origen: `TODO.md` (apartados «Features Avanzadas», «Optimizaciones», «Pendientes de Decisión» e «Investigar»). Sin documento de paso que los cierre: todas las ideas de este archivo son 💡.

Lo que **no** forma parte del diseño actual del juego. Se lista aquí para que ninguna sesión lo implemente por accidente sin pasar antes por el GDD.

## 🌐 Multiplayer

- 💡 Estructura de paquetes para multiplayer (decisión abierta en `TODO.md`).
- 💡 Análisis de opciones: tiempo real vs por turnos assíncrono.
- Riesgo de diseño conocido: la cola de iniciativa y la IA actual asumen un único mundo determinista en local.

## 🧩 Scripting y mods

- 💡 Sistemas de scripting para lógica de juego (la guía fija Rust/Bevy puro; nada de VM embebida está decidida).
- 💡 Librerías de UI más avanzadas que `bevy::ui` (evaluar Bevy UI vs egui/iced).

## 🎨 Gráficos más allá del diseño actual

- 💡 Iluminación dinámica (fuera del ciclo día/noche binario de 014).
- 💡 Sistema de animaciones para unidades más allá del sprite animado de 040 y el desplazamiento suave de 042.
- 💡 Efectos visuales de entorno (partículas de lluvia/nieve como tal; hoy el clima solo modifica números).

## ⚔️ Gameplay extendido

- 💡 Línea de visión (line of sight) real con oclusión por terreno.
- 💡 Áreas de efecto (AoE) para habilidades.
- 💡 **Objetivos de mapa variables** (herencia del predecesor, §8; hoy la victoria es aniquilación, ver 08):
  - **Asedio / Dominación**: capturar y retener el **70 % de las Casas durante 3 rondas** antes de que azote un clima de Nieve — depende de la captura de casas (A1) y del clima nieve, ambos inexistentes.
  - **Escolta / Extracción**: llevar al Héroe hasta un hexágono de fuga esquivando emboscadas en la Niebla de Guerra — depende de emboscadas (A4).
  - **Supervivencia**: resistir **10 rondas globales** en zonas elevadas (Colinas) aprovechando el Bono de Altura frente a oleadas masivas — es el más cercano al diseño actual (014/030 ya dan altura y oleadas).
- 💡 Más facciones além de jugador/enemigo (alianzas, neutrales).

## ⚙️ Optimizaciones

- 💡 Pooling de objetos para render.
- 💡 Carga diferida (streaming) para mapas grandes.
- 💡 Caché de pathfinding para mapas estáticos.
- 💡 Compresión de guardados grandes (el `.ron` de campaña es texto plano).

## 📜 Herencia del GDD predecesor (`doc/diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md`)

Mecánicas del documento de diseño original que la guía de 47 pasos **nunca convirtió en documento de paso**. Siguen vivas como intención de diseño; cualquier sesión que las toque debe decidir si las adopta y escribir su paso correspondiente:

- 💡 **Zonas de Control (ZoC)**: mover junto a un enemigo de cuerpo a cuerpo detiene el desplazamiento.
- 💡 **Estado de Guardia / Overwatch**: gastar los 2 PA en un disparo reactivo contra quien cruce el sector vigilado. El componente `EstadoGuardia` ya existe en `src/game_systems.rs` ✅ como placeholder sin uso.
- 💡 **Línea de visión (LoS)**: montañas y bosques bloquean proyectiles salvo atacando desde Colina.
- 💡 **Emboscadas en bosque**: enemigos en bosque invisibles hasta vecindad; los exploradores ganan relevancia.
- 💡 **Hambruna con números**: la bancarrota (003, ✅ en código) dejaba el aviso huérfano; el predecesor fijaba **−50 % daño y velocidad**. Decisión pendiente.
- 💡 **Casa = cobertura**: +20 % defensa a la Infantería Ligera guarneada en casa (la guía solo le da renta).
- 💡 **Aura de Mando del héroe**: +10 % daño/defensa a las 6 vecinas; de noche actúa como zona iluminada.
- 💡 **Héroes heridos en vez de muertos**: sin permadeath de héroe — caen y no se despliegan en el siguiente mapa.
- 💡 **Mitigación anti-bola de nieve**: mantenimiento progresivo (+5 % por unidad sobre 5), impuesto de suministro por distancia (hasta −40 % en casas lejanas), bono de chatarra/venganza al perder una unidad.
- 💡 **Curación de campaña pagada**: volver a tope cuesta Dinero (Puntos de Suministro Médicos), no es gratis.
- 💡 **Producción con tiempo**: unidades encargadas en Bases/Fábricas tardan X turnos y entran al final de la cola.
- 💡 **Licenciar tropas**: desmantelamiento voluntario de veteranos a cambio de dinero.
- 💡 **Clima ampliado**: nieve/helada (hiela el agua, paso de 1 PA), tormenta de arena, lluvia que convierte llanuras en pantanos; disparador del clima aún sin decidir.
- 💡 **Rasgo Nocturno**: unidad que ignora la penalización nocturna de rango a distancia y además gana **+15 % de evasión/daño** de noche (§7 del predecesor). Encajaría como rasgo de `RasgoCombate` junto a la noche de 014.
- 💡 **Costes de movimiento por noche** (bosque 2, montaña 3 de noche) — alternativa al modelo actual de costes por terreno/clima (07).
- 💡 **IA por arquetipos** (agresivo / guardián / estratega) — evolución del modelo de prioridades único de 023.
- 💡 **Objetivos de mapa variables**: asedio (70 % de casas 3 rondas), escolta/extracción del héroe, supervivencia 10 rondas.
- 💡 **Overworld de campaña**: gestión de tropas entre misiones con rutas ramificadas.
- 💡 **Previsualización determinista de combate**: daño estimado propio y de contraataque, y aviso de Ataque Combinado antes de confirmar (amplía la previsualización de ruta de 021).
- 💡 **Overlays del tablero**: `G` rejilla/alturas, `V` visión/niebla, `E` tint de ingresos por casa.
- 💡 **Anti-softlock**: escaramuzas de suministros procedurales infinitas si la campaña se vuelve matemáticamente inviable.

## 📐 Decisiones abiertas

- **Nomenclatura de veteranía**: el predecesor (§5) usaba rangos con nombre — **Recluta (Nivel 1) / Veterano (Nivel 2) / Élite (Nivel 3)** — frente al nivel numérico desde 0 de 017/018 y el `Veterano #N` del `.ron` (015/016). Falta decidir qué etiqueta ve el jugador en HUD y guardados (los umbrales y bonos de 017 no cambian sea cual sea la etiqueta).
- **Formato final de archivos de mapa**: JSON vs RON (022 genera procedural; 015 usa RON para campaña — tender a RON por coherencia, pero sin cerrar).
- Alternativas a Bevy para renderizado 2D puro: descartado de facto (la guía entera asume Bevy 0.20.1).
