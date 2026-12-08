# Assets y handles: una malla, N colores

> Concepto. Explica el patrón de dibujo del repo (`render_system.rs` y `configurar_escena` en
> `main.rs`): la geometría y el color **no son componentes**, viven en los recursos `Assets<T>` y la
> entidad solo guarda un `Handle` — una referencia barata de clonar. Comprobado contra la fuente de
> Bevy 0.20.1 (rustdoc de `bevy_asset::Handle` y `bevy_render`), no contra recuerdos.

![una malla para nueve hexágonos](assets/assets-y-handles/una-malla-nueve-hexagonos.svg)

## La idea en tres frases

1. Bevy separa **el dato pesado** (la malla con sus vértices, en GPU) de **la entidad ligera** (un
   `Mesh2d` que solo apunta al dato): el dato vive en un recurso-arena (`Assets<Mesh>`), y la
   entidad guarda un `Handle<Mesh>`, un identificador tipado.
2. `Handle` se clona **sin duplicar el asset**: las 9 casillas del tablero comparten *una* malla de
   hexágono y los 2 fichas comparten *una* malla de círculo; clonar un handle es copiar una
   referencia.
3. El contrato de la fuente (rustdoc de `Handle`): *modificar el asset lo cambia para **todos** los
   handles que lo referencian, y el asset vive mientras exista al menos un handle fuerte*. Hoy el
   repo no muta assets después del spawn, pero ese es el convenio que hace sharing gratis.

## Qué hace exactamente el código

`dibujar_tablero_inicial` (resumen real de `src/render_system.rs`):

```rust
let forma_hex = meshes.add(RegularPolygon::new(RADIO_HEXAGONO * 0.94, 6)); // 1 vez
let color_llanura = materials.add(Color::srgb(0.35, 0.55, 0.30));          // 2 veces…
let color_colina  = materials.add(Color::srgb(0.55, 0.45, 0.30));

for r in 0..3 { for q in (0 - r)..(3 - r) {
    let (material, terreno) = if q == 0 && r == 1 {
        (color_colina.clone(), TipoTerreno::Montana)   // la colina: OTRO material…
    } else {
        (color_llanura.clone(), TipoTerreno::Llanura)  // …misma malla
    };
    commands.spawn((CasillaVisual, Mesh2d(forma_hex.clone()), MeshMaterial2d(material), …));
}}
```

`Assets::add` («adds the given asset and allocates a new strong Handle for it», rustdoc 0.20.1) es
el único sitio donde se **crea** el dato; todo lo demás es `.clone()` del handle. Y el componente es
literalmente el handle: `Mesh2d(pub Handle<Mesh>)` — no hay capa extra.

Cuenta del repo entero:

| Dato pesado | Instancias | Quién lo comparte |
|---|---|---|
| hexágono `RegularPolygon` | **1** | las 9 casillas (`Mesh2d` idéntico) |
| círculo `Circle` | **1** | héroe y soldado (`configurar_escena`) |
| material verde llanura / marrón colina | 2 | 8 llanuras + 1 colina |
| material azul héroe / verde soldado | 2 | 1 ficha cada uno |

**11 entidades dibujadas, 2 mallas y 4 materiales.** El contrato lo fija el test
`las_nueve_casillas_comparten_malla` (bloque 1 de la
[batería de render](../../tests/bateria-tests-render-system.md)): las 9 casillas apuntan al mismo
`Handle` de malla.

## Por qué la colina es marrón sin geometría extra

Pregunta que sale sola al leer el bucle: si las 9 casillas comparten la *misma* malla, ¿cómo se
diferencian? Porque **el color no está en la malla**: `Mesh2d` dice *qué forma* dibujar y
`MeshMaterial2d` dice *con qué pintarla*. La colina cambia solo el segundo. Si mañana el mapa
crece, la escalera natural es **un material por tipo de terreno** (llanura, bosque, casa…), no una
malla por casilla — y si algún tipo de terreno necesita forma propia (un claro, un muro), entonces
sí: otra `meshes.add(...)` y su handle.

## Qué clona de verdad `.clone()`

Nada del asset. `Handle<A>` es un enum (`Strong(Arc<StrongHandle>) | Uuid(..)`, rustdoc 0.20.1) y
`clone` copia la referencia con su recuento: el asset se libera cuando cae **el último** handle.
Consecuencias prácticas para este repo:

- El `.clone()` dentro del bucle de spawn es gratis en memoria de juego; lo que cuesta es el
  `commands.spawn` (11 entidades, no 11 geometrías).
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