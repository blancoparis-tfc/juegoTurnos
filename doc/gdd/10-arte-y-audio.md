# 10 — Arte y audio

> Pasos de origen: 039, 040, 041, 042 (arte y animación), 033–036 (audio, pendiente de destilar)

## 🎨 Dirección de arte (041)

> **Estilo predecesor (superado)**: el GDD original (§10) planteaba «arte de fantasía o ciencia ficción con bordes muy definidos (estilo **figuras de juego de mesa**)», **fichas estáticas** recortadas sobre fondo plano, y **marcos, medallas e iconos dibujados por código** para denotar nivel, rasgos o condición de héroe, con atmósfera por **tint + partículas de código** sobre los assets. La guía lo sustituyó oficialmente por el estilo de 041 (hand-painted, *Into the Breach*/*FE Heroes*) con sprite sheets animados (040) y desplazamiento suave (042). Se registra aquí solo como referencia histórica de la que divergió la guía.

Estilo objetivo: **ilustración 2D hand-painted/vectorial nítida con contornos limpios**, referencias *Into the Breach* y *Fire Emblem Heroes*. Perspectiva `top-down tactical RPG view` con ligero 3/4, asset único centrado. Iluminación cenital suave (top-left), sin sombras proyectadas que invadan hexágonos vecinos.

- **Colores de bando** (regla de legibilidad táctica): 🟦 aliados = azul/dorado (royal blue + gold trim); 🟥 enemigos = rojo/hierro oscuro (crimson, dark red, iron).
- **Paletas de terreno**: bosque verde esmeralda rico, agua turquesa profunda, llanura pradera verde con flores y guijarros, montaña roca gris con picos nevados.
- **Flujo de producción**: prompts con estructura fija de 5 bloques (sujeto/rol, perspectiva, estilo fijo, iluminación+paleta, aislamiento de fondo blanco puro o magenta `#FF00FF`) → recorte con varita mágica (tolerancia 25) → recorte de bordes (trim) → **PNG-24/32 con alfa**. Losetas con aspect ratio 7:8, unidades 1:1.
- Herramientas libres contempladas: LibreSprite/Aseprite/Piskel (pixel), Inkscape/Figma (vector), Kenney.nl (*Hexagon Pack*, *Micro Roguelike*, CC0) e Itch.io como recursos libres.

## 📐 Geometría y tamaños de asset (039, 041)

| Elemento | Valor |
|---|---|
| `RADIO_HEXAGONO` | **40.0 px** (pointy-top: ancho √3·40 ≈ 69.28, alto 80.0) |
| Loseta de terreno | **138 × 160 px** (aspecto 7:8) generada, o **120 × 140 px** (Kenney Hexagon Pack, CC0) |
| Sprite de unidad (creado) | 64 × 64 px (también se admite 32×32) |
| Ficha mostrada en pantalla | `custom_size` (56.0, 56.0) |
| Filtro de imagen | **Nearest** (`ImagePlugin::default_nearest()`) para pixel art; **linear** (`ImagePlugin::default_linear()`) si el terreno son losetas vector de Kenney (048) |
| Capas Z del juego | terreno **0.0** → velo de niebla **2.0** → indicadores **5.0** → unidades **10.0** |

Roster visual inicial: `comandante.png`, `arquero.png` (aliados), `orco.png`, `arquero_esqueleto.png` (enemigos); terrenos `hex_llanura/bosque/montana/agua.png` en `assets/sprites/`. 📝 (los PNG aún no existen en el repo)

### Losetas de terreno prehechas: Kenney Hexagon Pack (048) 💡

Alternativa a generar las losetas con IA: el **Hexagon Pack** de Kenney (**CC0**, sin atribución obligatoria). Sus tiles miden **120 × 140 px** (`w/h ≈ 0.857 ≈ √3/2`) → hexágonos **pointy-top regulares** con circunradio 70 px, la misma geometría de `a_pixel`, en el estilo vector con contorno que define esta sección. Cobertura real medida sobre el pack: `grass` → Llanura, `stone` + decoración `rockGrey_*` → Montaña, `grass` + `treePine_*` → Bosque; **no trae losetas de Agua** (se generan con los prompts de arriba o se pintan con color plano). Las **fichas de unidad no** se compran: `Tiny Dungeon` es pixel art y choca con el terreno vector. Reglas de integración (UV con `ColorMaterial::uv_transform`, capa `Z = 1.0` para decoraciones, filtro linear) en `doc/Parte5-imagines/048-*`.

## 🎞️ Animación (040, 042)

- **Sprite sheets** con `TextureAtlasLayout`: hoja `256 × 64` px = 4 cuadros de 64×64; idle cicla índices 0..=3 con temporizador repetidor de **0.18 s**; ataque usa fila extra (índices 4..=7) durante **0.5 s**, disparado junto al `EventoAtaque`. Volteo horizontal con `flip_x` según la dirección del movimiento. Componente `AnimacionSprite { indice_inicio, indice_fin, temporizador }`. 💡/📝
- **Desplazamiento suave** (waypoint movement): la lógica `PosicionHex` salta a la casilla destino **al instante** (los turnos y el combate nunca esperan a la animación), mientras el componente temporal `RutaMovimientoVisual { puntos_restantes: VecDeque<Vec2> }` desliza la ficha a **280.0 px/s** hexágono a hexágono (cola construida desde la ruta del A*, sin el origen). Al terminar cada tramo emite `EventoSonido(TipoSonido::Paso)`; al vaciarse se elimina el componente. Volteo automático con umbral ±1.0 px en X. El despliegue de reserva se coloca instantáneamente (sin ruta). 📝

## 🔊 Audio (033–036) 📝

Formato de trabajo: **Ogg Vorbis (.ogg)** en `assets/audio/` (6 clips: `musica_batalla`, `paso`, `espada`, `flecha`, `curacion`, `victoria`). Herramientas sugeridas: ChipTone, jsfxr, Audacity, Freesound.org, OpenGameArt.org. El audio es **reactivo y desacoplado**: ningún sistema carga clips, todos emiten `EventoSonido(TipoSonido)` que consume `audio_system.rs`.

### Efectos (033)

Catálogo `TipoSonido { Paso, Espada, Flecha, Curacion, Victoria }` y qué los dispara:

| Sonido | Disparador |
|---|---|
| Espada / Flecha | `procesar_combate`: atacante con `Rasgo::Distancia` → flecha; si no, espada |
| Paso | cada casilla recorrida (movimiento animado, 042) |
| Curacion | habilidad Vendaje de Campo (031) |
| Victoria | `verificar_fin_batalla` con enemigos a 0 |

Los 5 clips se **precargan en Startup** (`BancoSonidos`) → suenan en 0 ms; cada efecto es una entidad `AudioPlayer` con `PlaybackSettings::DESPAWN` (se autodestruye); varios efectos se mezclan sin cortarse.

### Música (034) y transiciones (035 → sustituida por 036)

- `musica_batalla.ogg` en bucle infinito (`PlaybackSettings::LOOP`) con una entidad `MusicaFondo` **inmune a la limpieza de mapa** (no se corta al regenerar).
- Tecla `M`: mute on/off que **no reinicia la pista** (silencia el sink, sigue sonando en segundo plano).
- **Escala de volúmenes fija**: efectos **1.0 (100 %)**, música en combate **0.35**, música atenuada en Victoria/Derrota **0.08**, silencio **0.0**.
- Transición definitiva (036, deja obsoleto el ducking instantáneo de 035): disparadores `OnEnter(Victoria/Derrota)` y `OnExit(…)` solo fijan un **volumen objetivo** en `VolumenObjetivoMusica`; un interpolador en `Update` acerca el volumen real al objetivo a `VELOCIDAD_FADE = 0.35`/s → fade in de arranque 0→0.35 ≈ **1 s**, fade out 0.35→0.08 ≈ **0.77–0.8 s**. Umbral de reposo 0.001 para no tocar el sink en reposo. Regla de respeto al usuario: nunca se ajusta el volumen si está en mute con `M`.
