# Plan 027 — concepto «El sprite: una imagen colgada de una entidad» en `doc/conceptos/ecs/`

Sesión del 2026-12-03. Objetivo: documentar en `doc/conceptos/ecs/` **qué es un sprite** desde el
punto de vista del ECS (componentes + assets, no un «objeto mágico 2D»), con el contraste real del
repo: hoy el tablero y las unidades se dibujan con `Mesh2d` + `ColorMaterial`, y los pasos 040/048
prometen `Sprite` + `TextureAtlas` y texturas sobre la malla. **No se toca `src/`.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

## Contexto verificado (antes de escribir)

- En `src/` **no existe ningún `Sprite`**: `render_system.rs` dibuja con
  `Mesh2d(forma_hex)` + `MeshMaterial2d<ColorMaterial>` + `Transform` (`:83-85`), suelo en Z=0 y
  unidad en Z=10 (`:110`). La palabra «sprite» solo aparece como nombre coloquial en el test
  `cambio_de_posicion_mueve_el_sprite` (`render_system.rs:297-337`).
- API verificada en la fuente fijada (`Cargo.toml` → bevy 0.20.1):
  - `bevy_sprite-0.20.1/src/sprite.rs:13`: *«Describes a sprite to be rendered to a 2D camera»*;
    `pub struct Sprite` (:17), campo `texture_atlas: Option<TextureAtlas>` (:22), `rect: Option<Rect>`
    (:37), constructor `from_atlas_image` (:64); `#[require(Transform, Visibility, VisibilityClass, Anchor)]` (:14).
  - **`Image`, `TextureAtlas` y `TextureAtlasLayout` viven en el crate `bevy_image`**
    (`bevy_image-0.20.1/src/image.rs:634`; `texture_atlas.rs:104` `TextureAtlasLayout`, :133 `from_grid`,
    :214 `TextureAtlas`, :218 `pub index`).
- El paso `doc/Parte5-imagines/040-ANIMACIÓN-DE-SPRITES.md` promete `TextureAtlasLayout::from_grid
  (UVec2::new(64,64), 4, 1, ..)` + componente `AnimacionSprite`; habla de «Bevy 0.15+» — el
  concepto corrige la ubicación de los tipos a 0.20.1 sin reescribir el paso.
- El paso `048-INTEGRACION-DE-ASSETS-KENNEY-HEXAGON-PACK.md` usa la otra vía: textura dentro de
  `ColorMaterial { texture: Some(handle) }` sobre `Mesh2d` con corrección de UV (`uv_transform`,
  `RADIO_PNG = 70.0`), citando el ejemplo oficial `2d/mesh2d_repeated_texture.rs`.
- Regla del repo: los tests montan `MinimalPlugins` → **no hay cámara ni render**: un test jamás
  comprueba un «sprite dibujado», solo componentes (`With<Mesh2d>`, `With<MeshMaterial2d<..>>` en
  `render_system.rs:176-180`).

## Fase 1 — Documento nuevo `doc/conceptos/ecs/el-sprite.md`

- [x] Estructura calcada de `comandos-diferidos.md` / `world-mut.md`: blockquote de alcance,
      «Qué es», «Desde el ECS», «Sprite vs Mesh2d (lo que usa este repo)», «Sprite sheets y
      TextureAtlas», «Trampas», «Dónde encajará en este proyecto», «Relacionado». — 2026-12-03
- [x] Secciones de contenido: — 2026-12-03
      1. Qué es: el componente `Sprite`, tabla de sus 9 campos reales citados en `sprite.rs:17-27`,
         y el detalle `#[require(Transform, …)]` (:14) que explica por qué mover un sprite = mutar
         su `Transform`.
      2. Desde el ECS: entidad ligera (id + Transform + Sprite + Handle) vs `Assets<Image>`
         pesado y compartido (misma lección del `Handle<Mesh>` de las 9 casillas, test
         `las_nueve_casillas_comparten_malla`, `render_system.rs:244`).
      3. Sprite vs Mesh2d: tabla comparativa + la colisión de vocabulario del test
         `cambio_de_posicion_mueve_el_sprite` (`render_system.rs:299`).
      4. Sprite sheets y `TextureAtlas`: `TextureAtlasLayout::from_grid`, `TextureAtlas{layout,index}`,
         `Sprite::from_atlas_image`; corrección del crate 0.15+→0.20.1 (`bevy_image`); el
         `AnimacionSprite` del paso 040 mutando `atlas.index` con `Query` (enlaza `world-mut.md`).
      5. Z y orden: `Transform.z` manda (suelo Z=0, unidad Z=10, `render_system.rs:110`).
- [x] Tabla de trampas: carga asíncrona por `AssetServer` (rutas relativas a `assets/`); PNG sin
      alfa = cuadrado; unidades del mundo = píxeles; `color` es tinte multiplicativo;
      `atlas.index` se muta con `Query` (nunca `world_mut()` dentro del schedule); con
      `MinimalPlugins` nada se dibuja. — 2026-12-03
- [x] «Dónde encajará»: tabla Hoy (`CasillaVisual`+`Mesh2d`), Paso 048 (textura en
      `ColorMaterial`+UV), Paso 040 (`src/animation_system.rs`, aún no existe); el orden no es
      casual. — 2026-12-03

## Fase 2 — SVG nuevos en `doc/conceptos/ecs/assets/el-sprite/`

- [x] `anatomia-de-un-sprite.svg`: la ficha como bolsa de componentes (Transform/Sprite/Handle) →
      el Handle apunta a `Assets<Image>` → la cámara 2D proyecta el quad; notas del `#[require(…)]`
      y de «mover el sprite = mutar el Transform». — 2026-12-03
- [x] `sprite-vs-mesh2d.svg`: carril ámbar «paso 040 objetivo» (Sprite + TextureAtlas, hoja 4×1 de
      64 px, índice ▲ avanzando) vs carril cian «hoy + 048» (Mesh2d hex + ColorMaterial, plano y con
      textura+UV); barra inferior de terreno común (Transform, Z=0/Z=10, misma cámara 2D). — 2026-12-03
- [x] Hoja de estilo de `AGENTES.md`: `viewBox` autoescalado + `width="100%"`, fondo `#0f172a`
      `rx="12"`, paneles `#1e293b`/`#334155`, acentos cian `#38bdf8`, ámbar `#f59e0b`, verde
      `#4ade80`, azul `#60a5fa`; solo glifos seguros ✓ ✗ ▲ · «»; hex pointy-top según fórmula. — 2026-12-03

## Fase 3 — Enlaces desde los documentos vivos

- [x] `doc/conceptos/ecs/readme.md`: fila nueva en «Qué hay en esta carpeta» + posición 2 en «Orden
      recomendado» (vocabulario de `render_system.rs` que ya está escrito). — 2026-12-03
- [x] `doc/tests/bateria-tests-render-system.md`: enlace al concepto donde habla de «sprite» (intro),
      sin reescribir el texto existente. — 2026-12-03 (el archivo sigue sin trackear de la sesión 023/025; el enlace queda en el árbol para cuando se comite)
- [x] `doc/conceptos/ecs/world-mut.md`: línea en «Relacionado» hacia `el-sprite.md` (caso práctico:
      mutar `atlas.index` con `Query`). — 2026-12-03
- [x] NO se tocan los pasos históricos (`Parte5-imagines/040`, `048`): el concepto enlaza hacia
      ellos y anota la corrección del crate. — 2026-12-03

## Verificación

- [x] Cada SVG nuevo parsea como XML y tiene `viewBox` (`[xml](Get-Content …)`). — 2026-12-03
- [x] Todas las rutas `![]()` y enlaces `[]()` del md nuevo y de los tocados resuelven. — 2026-12-03
      (nota: `bateria-tests-combat-system.md` aparece «ROTA» en el chequeo porque el usuario la
      MOVIÓ a `doc/tests/bateria-tests/` sin commit; esos enlaces son preexistentes en HEAD, no de
      esta sesión, y se quedan fuera del alcance)
- [x] Revisión visual de los SVG en navegador (Edge headless sobre `python -m http.server`): sin
      recortes, desbordes, solapamientos ni glifos tofu. — 2026-12-03 (2ª pasada: corregido un
      solape del marcador ▲ con «fotogramas» y el texto «imagen recortada» al borde del panel)
- [x] Citas de código `archivo:línea` comprobadas contra `src/` y contra `bevy_sprite-0.20.1` /
      `bevy_image-0.20.1`. — 2026-12-03
- [x] `cargo test` sigue en verde (solo docs). — 2026-12-03 (57 passed, 0 failed)

## Cierre

- [x] Marcar todas las casillas de este plan con fecha. — 2026-12-03
- [x] Commit **solo con los archivos de esta sesión** (el-sprite.md, sus 2 SVG, readme.md,
      world-mut.md, y este plan). `bateria-tests-render-system.md` queda fuera (archivo de otra
      sesión, aún sin trackear). Sin push salvo que se pida. — 2026-12-03
