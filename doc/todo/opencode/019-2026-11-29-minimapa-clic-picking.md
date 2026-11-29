# 019 — Migrar el clic del minimapa (paso 046) de `Interaction` a picking (Bevy 0.20.1)

**Abierta:** 2026-11-29 (derivada de la casilla P23, aplazada en el plan 018).

## Contexto

`doc/Parte5-imagines/046-CLIC-EN-EL-MINIMAPA-PARA-CENTRAR-CAMARA.md` detecta hover/clic/arrastre sobre el minimapa con `Interaction` + `Changed`, que en 0.20.1 es un alias **deprecado** (`bevy::ui::DeprecatedInteraction`): compila con warning. El 046 ya lleva una nota de deprecación arriba (añadida en la sesión del 018); este plan la ejecuta y la elimina.

Piezas de picking verificadas contra el índice `bevy-manual` de 0.20.1 (2026-11-29):

- `PointerOver` / `PointerOut` (en `bevy::picking`): **burbujean a los ancestros** vía `ChildOf` → al pasar sobre una celda hija, el propio `ContenedorMinimapa` recibe el evento (campo `entity` = ancestro).
- `PointerClick { entity, pointer, button: PointerButton, hit, duration, count }` — útil si se quisiera semántica «soltar sobre el panel»; no hace falta para mantener el arrastre actual.
- `ButtonInput<PointerButton>` (recurso genérico de `bevy::input`) con `pressed/just_pressed(PointerButton::Primary)` — equivalente frame-a-frame del antiguo `Interaction::Pressed`.
- `RelativeCursorPosition` **sigue vigente** (mismo campo `normalized` en `[-0.5, +0.5]`): la proyección a mundo del 046 no cambia.
- Observers: `App::add_observer(sistema)` con primer parámetro `On<E>`.
- `Pickable { should_block_lower, is_hoverable }` existe por si algún hijo debe dejar de tapar (no se espera que haga falta: el panel UI ya bloquea por defecto en el backend de UI).

## Pasos (uno por cambio)

- [ ] **C1.** `construir_minimapa_ui` en 046: quitar `Interaction::default()` del spawn del panel y **mantener** `RelativeCursorPosition::default()` (no se necesita componente extra: el backend de picking de UI recoge todos los nodos visibles). Ajustar el comentario del spawn.
- [ ] **C2.** Añadir en 046 el componente marcador y los dos observers de hover (sección 1 del doc, tras el spawn):

  ```rust
  /// Marcador: el cursor está sobre el minimapa (incluidas sus celdas hijas)
  #[derive(Component)]
  pub struct CursorSobreMinimapa;

  fn senalar_hover_minimapa(
      ev: On<PointerOver>,
      q_panel: Query<Entity, With<ContenedorMinimapa>>,
      mut commands: Commands,
  ) {
      if let Ok(ent) = q_panel.get(ev.entity) {
          commands.entity(ent).insert(CursorSobreMinimapa);
      }
  }

  fn quitar_hover_minimapa(
      ev: On<PointerOut>,
      q_panel: Query<Entity, With<ContenedorMinimapa>>,
      mut commands: Commands,
  ) {
      if let Ok(ent) = q_panel.get(ev.entity) {
          commands.entity(ent).remove::<CursorSobreMinimapa>();
      }
  }
  ```

  y registrarlos: `.add_observer(senalar_hover_minimapa).add_observer(quitar_hover_minimapa)` (añadir la línea de registro al fragmento de `main.rs` del doc). Comentar que `PointerOver`/`PointerOut` burbujean a ancestros.
- [ ] **C3.** Reescribir `procesar_clic_minimapa` en 046 con la misma semántica (clic y arrastre):

  ```rust
  pub fn procesar_clic_minimapa(
      botones: Res<ButtonInput<PointerButton>>,
      q_minimapa: Query<&RelativeCursorPosition, (With<ContenedorMinimapa>, With<CursorSobreMinimapa>)>,
      mut q_camara: Query<&mut Transform, With<Camera2d>>,
  ) {
      if !botones.pressed(PointerButton::Primary) { return; }
      let Ok(cursor_rel) = q_minimapa.single() else { return; };
      let Some(pos_norm) = cursor_rel.normalized else { return; };
      // ... proyección a mundo y centrado de cámara: idénticos a los actuales
  }
  ```

  (conservar el cuerpo de proyección `pos_norm * (ancho_mundo, alto_mundo)` y el inverso del eje Y tal cual está hoy).
- [ ] **C4.** Bloqueo del tablero en `detectar_clic_tablero` (sección del doc que consulta `&Interaction`): cambiar a

  ```rust
  q_cursor_mm: Query<(), (With<ContenedorMinimapa>, With<CursorSobreMinimapa>)>,
  // ...
  if q_cursor_mm.single().is_ok() { return; } // el cursor está sobre el minimapa
  ```

- [ ] **C5.** Prosa del 046: actualizar la sección «¿Cómo funciona…?» (punto 1 y 3), los ejemplos prácticos (menciones a `Interaction::Pressed`/`Interaction::None`) y **eliminar la nota de deprecación** del encabezado (ya no aplica tras la migración).
- [ ] **C6.** Cierre del cabo suelto: en `doc/Parte5-imagines/046-*.md` no debe quedar ninguna mención activa a `Interaction` (revisar también el SVG/.assets si ilustraba el flujo), y en el plan 018 anotar en P23 «→ ejecutada en el plan 019».

## Verificación

- [ ] **V1.** `rg -n "Interaction" doc/Parte5-imagines/046-*.md` → 0 coincidencias salvo explicaciones históricas («antes era Interaction»).
- [ ] **V2.** Revisar cada bloque de código resultante contra `bevy-manual` (`On`, `add_observer`, `PointerOver`, `PointerOut`, `ButtonInput<PointerButton>`, `RelativeCursorPosition`); si el 046 llega a implementarse en `src/` (hoy el código real va por ~003), validar con `bevy_validate_systems` y `cargo check`.

## Notas

- No usar `MessageReader<PointerClick>` para el minimapa salvo que se quiera cambiar la semántica a «pulsar y soltar sobre el panel»: con `ButtonInput<PointerButton>` + marcador de hover se conserva el comportamiento actual (Pressed por fotograma → arrastre tipo radar).
- Si al probarse en el juego las celdas hijas del minimapa llegaran a «comerse» el hover, añadir al panel `Pickable { should_block_lower: true, is_hoverable: true }` explícito.
