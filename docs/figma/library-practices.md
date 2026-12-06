# Design-file library practices

How the Isonomic UI library file in Figma is built. The file mirrors code, so
every rule here exists to keep the two in step. Progress per page is in
[progress.md](progress.md).

Sources: Figma's help centre and best-practice guides on components, variants,
component properties, variables, modes, styles, auto layout, naming and
publishing; its plugin interface reference; the library-building guidance that
ships with its design tools for agents; and practitioner articles on atomic
composition and building components for consumption.

## Order of work

1. Variables and styles.
2. Icons and the smallest elements.
3. Components composed from those, as instances.
4. A review frame per page showing every state as instances.

Nothing is built before the layer under it exists and has been checked.

## Variables

- Two tiers. A primitives collection holds raw values and is hidden from
  publishing, with no scopes. A semantic collection aliases it; components
  bind to semantic variables only. A raw value never appears twice.
- Light and dark are modes on the semantic colour collection, never variants.
  Light is the left-most mode, so it is the default.
- A tint (a colour at a fixed alpha, such as ink at 6%) is its own semantic
  variable, because a variable cannot carry a separate opacity.
- Sizes are number variables: spacing, radius, control size, stroke width.
  Spacing variables are named by their pixel value.
- Type uses string variables for family and style and number variables for
  size and line height, bound into text styles.
- Every variable has explicit scopes (fill, text, stroke, gap, radius, size),
  a description, and web code syntax giving the name used in code.
- Names use slashes: `color/surface-inset`, `space/6`, `radius/lg`.

## Styles

- Variables hold single values. Styles hold composites: text styles, shadows
  and gradients. Style fields bind to variables so styles follow the mode.
- One type ramp. Text styles carry no colour; colour is bound on the layer.
- Style names are grouped with a slash: `sans/13/medium`, `shadow/button`.

## Components and variants

- Variants are for state, size and layout. Theme is a mode, an icon is an
  instance swap, optional content is a boolean, free content is a slot.
- Variant names are `Property=Value, Property=Value`. Property names and
  values match the code's prop names and values. No `Property 1`.
- Every state the code can show is a variant: default, hover, pressed, focus,
  disabled, loading, plus selected, open or invalid where they apply.
- The default variant sits top-left. Variants are laid out in a labelled
  grid; a set is never left stacked.
- Keep a set near 30 variants. Past about 50, split it by intent or move an
  axis into a nested base component.
- Layer names are identical across variants ("Label", "Icon", "Container"),
  so overrides survive a variant change.

## Properties

- Text a person edits gets a text property. Optional parts get a boolean
  property. Icons get an instance-swap property with preferred values.
- Nested instances are exposed rather than having their properties declared
  again on the parent.
- Properties are ordered: variants, booleans, instance swaps, text.

## Composition

- A component that contains another holds an instance of it, never a redrawn
  copy. A fix to a base element reaches everything built from it.
- Building blocks that are not for direct use are prefixed with `.` so they
  stay out of the published library.
- Slots are nested frames, never the component's top layer.

## Auto layout

- Every frame with related children uses auto layout. Absolute position is
  only for overlays: focus rings, badges, indicators.
- Padding, gap, radius and stroke width are bound to variables. Sizes come
  from the code: hug where the code sizes to content, fill where it stretches,
  fixed with a size variable where it sets a height or width.
- A parent cannot hug on an axis where a child fills. Wrapping text has a
  fixed width and auto height.
- Strokes are drawn inside, as code measures the border box.

## Naming

- Components: `Family/Part` in title case, such as `Button/Icon button`.
- Layers are named for their role. No "Frame 12", no "Rectangle".
- Pages: Cover, Foundations, Icons, then one page per category of
  `docs/COMPONENT-CATALOG.md`, in the catalog's order.

## Documentation

- Every component and set has a description: what it is, when to use it, and
  the code name it mirrors. Variables and styles have one too.
- Each page has a title, the main components in named sections, and a review
  frame of instances beside them.

## Publishing

- The file must sit in a team project, not in drafts, to publish.
- Only semantic variables, styles and public components publish. Primitives
  and `.`-prefixed parts do not.

## Checks before a page is called done

- No raw colour, spacing or radius: everything is bound.
- Every variable is scoped and described; no unnamed properties; no
  conflicting variants.
- Composed components contain instances, and a base change shows through.
- Each component behaves under hug, fill and a longer label.
- The page renders correctly in light and dark.
- Values match the source: size, padding, gap, radius, type and colour, read
  from the pinned reference source, not from a screenshot.
- Controls are at least 24 by 24 pixels, and boundaries, states and focus
  rings reach 3:1 contrast.
