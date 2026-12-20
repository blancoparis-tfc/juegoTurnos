# Assets y handles: una malla, N colores

> Concepto. Explica el patrón de dibujo del repo (las 61 losetas en `render_system.rs`, la oleada y
> el despliegue en `game_systems.rs` y el núcleo de reserva en `save_system.rs`): la geometría y el
> color **no son componentes**, viven en los recursos `Assets<T>` y la entidad solo guarda un
> `Handle` — una referencia barata de clonar. Comprobado contra la fuente de Bevy 0.20.1 (rustdoc de
> `bevy_asset::Handle` y `bevy_render`), no contra recuerdos.

![una malla para 61 hexágonos](assets/assets-y-handles/una-malla-61-hexagonos.svg)

## La idea en tres frases

1. Bevy separa **el dato pesado** (la malla con sus vértices, en GPU) de **la entidad ligera** (un
   `Mesh2d` que solo apunta al dato): el dato vive en un recurso-arena (`Assets<Mesh>`), y la
   entidad guarda un `Handle<Mesh>`, un identificador tipado.
2. `Handle` se clona **sin duplicar el asset**: las 61 losetas del tablero comparten *una* malla de
   hexágono y las fichas usan círculos (dos instancias: una por sistema de spawn — la de la oleada y
   la de la reserva—); clonar un handle es copiar una referencia.
3. El contrato de la fuente (rustdoc de `Handle`): *modificar el asset lo cambia para **todos** los
   handles que lo referencian, y el asset vive mientras exista al menos un handle fuerte*. Hoy el
   repo no muta assets después del spawn, pero ese es el convenio que hace sharing gratis.

## Qué hace exactamente el código

`dibujar_tablero_inicial` (resumen real de `src/render_system.rs:103-127`):

```rust
let hex_mesh = meshes.add(RegularPolygon::new(RADIO_HEXAGONO * 0.95, 6)); // 1 vez
let mat_llanura = materials.add(Color::srgb(0.45, 0.68, 0.35));           // 5 materiales…
let mat_bosque = materials.add(Color::srgb(0.18, 0.42, 0.22));            // …de bioma

for (coord, terreno) in tablero.casillas.iter() {                         // 61 losetas
    let material = match terreno {
        TipoTerreno::Llanura => mat_llanura.clone(),                      // mismo handle…
        TipoTerreno::Bosque => mat_bosque.clone(),                        // …otro color
        // …Montana, Agua y Casa con sus clones
    };
    commands.spawn((CasillaVisual, Mesh2d(hex_mesh.clone()), MeshMaterial2d(material), …));
}
```

`Assets::add` («adds the given asset and allocates a new strong Handle for it», rustdoc 0.20.1) es
el único sitio donde se **crea** el dato; todo lo demás es `.clone()` del handle. Y el componente es
literalmente el handle: `Mesh2d(pub Handle<Mesh>)` — no hay capa extra.

Cuenta de la escena real (cadena de `Startup` completa):

| Dato pesado | Instancias | Quién lo comparte |
|---|---|---|
| hexágono `RegularPolygon` | **1** | las 61 losetas (`Mesh2d` idéntico) |
| círculo `Circle` | **2** | una por sistema de spawn: la de la oleada (`generar_oleada_enemiga`, que orco y trasgo comparten) y la de la reserva (`desplegar_reserva_en_tablero`, que héroe y arquero comparten) |
| materiales de bioma (llanura, bosque, montaña, agua, casa) | 5 | una loseta por bioma según `TableroTactico` (21/21/13/6 + casa sin usar en semilla 1042) |
| materiales de ficha (rojo de la oleada, azul héroe, verde veterano) | 3 | el rojo lo comparten las dos fichas enemigas; azul y verde, una cada uno |

**65 entidades dibujadas (61 losetas + 4 fichas), 3 mallas y 8 materiales.** El contrato del
hexágono lo fija el test `las_sesenta_y_una_casillas_comparten_malla` (bloque 1 de la
[batería de render](../../tests/bateria-tests-render-system.md)): las 61 losetas apuntan al mismo
`Handle` de malla.

## Por qué cada bioma es de otro color sin geometría extra

Pregunta que sale sola al leer el bucle: si las 61 losetas comparten la *misma* malla, ¿cómo se
diferencian? Porque **el color no está en la malla**: `Mesh2d` dice *qué forma* dibujar y
`MeshMaterial2d` dice *con qué pintarla*. Cada bioma cambia solo el segundo — la escalera natural
**un material por tipo de terreno** (llanura, bosque, montaña, agua, casa) ya está recorrida en
`dibujar_tablero_inicial`. Si algún tipo de terreno necesita forma propia (un claro, un muro),
entonces sí: otra `meshes.add(...)` y su handle.

## Qué clona de verdad `.clone()`

Nada del asset. `Handle<A>` es un enum (`Strong(Arc<StrongHandle>) | Uuid(..)`, rustdoc 0.20.1) y
`clone` copia la referencia con su recuento: el asset se libera cuando cae **el último** handle.
Consecuencias prácticas para este repo:

- El `.clone()` dentro del bucle de spawn es gratis en memoria de juego; lo que cuesta es el
  `commands.spawn` (65 entidades, no 65 geometrías).
- Si algún día se quiere *mutar* un material compartido (parpadeo de selección, terreno herido),
  tocará `materials.get_mut(&handle)` — y entonces hay que recordar la frase 3: **todas** las
  entidades con ese handle ven el cambio. Para «un solo hexágono distinto» o se crea un handle
  propio o se pinta encima con otra entidad.
- Los assets del motor (`Assets<Mesh>`, `Assets<ColorMaterial>`) son **recursos del mundo**: en los
  tests hay que sembrarlos a mano (`app.insert_resource(Assets::<Mesh>::default())`) porque
  `MinimalPlugins` no trae el render — así lo hace `app_escena()` de la
  [batería de `main`](../../tests/bateria-tests-main.md).

## Qué NO cubre esta página

- Qué es un `Sprite` y por qué el tablero usa `Mesh2d` en vez de imágenes: [el-sprite.md](el-sprite.md).
- Cargar texturas/mallas de disco (el paso 040+ de gráficos): los assets de hoy se generan en
  código (`RegularPolygon`, `Circle`, colores).
- El HUD (`Bevy UI`): [hud-bevy-ui.md](hud-bevy-ui.md).

## Relacionado

- Por qué los `Assets<T>` llegan como parámetros `ResMut`: [fundamentos-ecs.md](fundamentos-ecs.md)
  (recursos) y [comandos-diferidos.md](comandos-diferidos.md) (el spawn que guarda los handles).
- Pruebas del sharing: [batería de render](../../tests/bateria-tests-render-system.md), bloque 1.
- Dibujo de las unidades sobre el tablero y el picking que las selecta:
  [camara-y-espacios-de-coordenadas.md](camara-y-espacios-de-coordenadas.md).