# Design-file library progress

The Isonomic UI library file in Figma, built by the rules in
[library-practices.md](library-practices.md).

- File: <https://www.figma.com/design/4XP8nEcRjlab99QQhX9JmW>
- State on 6 December 2026: the file exists and is empty. Nothing is built.

## What happened

| Step | Result |
|---|---|
| Research and practices summary | Done: [library-practices.md](library-practices.md) |
| Create the file "Isonomic UI" | Done, in the drafts of the Professional team. Not in the "Isonomic Cloud" project: see below |
| Variables, styles, icons, components | Not started: the write login stopped working after the file was created |

### The project could not be targeted

Creating a file in a project needs the project's id, and neither login can
list projects. The read token answers `GET /v1/teams/<team>/projects` with:

```
HTTP 403 {"error":true,"status":403,"message":"Invalid scope: [...]"}
```

Its scopes do not include `projects:read`. The write login has no tool that
lists projects, and the same request with it returns
`404 {"status":404,"err":"Not found"}`. The file was therefore created in
drafts. It was put in the Professional team because the Starter team allows
three pages per file and this library needs 23.

To fix: move the file into "Isonomic Cloud" by hand, or give the next run the
project's id (the number at the end of the project's address).

### Writing stopped

The write login worked for the first calls (identity, guidance, file
creation, session). Every call after that fails at connection with:

```
401 Unauthorized
www-authenticate: Bearer resource_metadata="https://mcp.figma.com/.well-known/oauth-protected-resource",scope="mcp:connect"
```

The stored login still shows 90 days to expiry, so the access token was
invalidated, most likely by a refresh somewhere else: a refresh rotates the
pair. This job did not refresh it. The login's own note says a refresh must
write the new pair back, and this job's role is refused permission to write
that secret, so a refresh here would have left the stored login dead for
everyone.

To fix: store a fresh pair in the login secret, or let the job role write
that one secret so a run can refresh and save.

## Decisions taken, for the next run

- Component anatomy, sizes, spacing, radii and colours come from the first
  reference library's source at the commit the parity harness pins. Its
  theme has 13 colour tokens in light and dark, seven button tokens, and
  radii of 8, 10, 12 and 16px plus a 22px shell.
- Type is IBM Plex Sans and IBM Plex Mono, as the parity harness forces on
  both sides. Icons are the bundled set in `crates/assets/assets/icons`,
  one base component each, swapped by instance.
- Open for Omar: whether the file should also carry the Isonomic theme of
  [design-language.md](../design-language.md) as two more colour modes. The
  token names differ, so it needs a mapping first.

### Foundations, read from the source

Colours, light then dark:

| Token | Light | Dark |
|---|---|---|
| background | `#f7f7f8` | `#0c0c0c` |
| foreground | `#161618` | `#f5f5f5` |
| surface | `#ededef` | `#191919` |
| surface-inset | `#ffffff` | `#101010` |
| surface-raised | `#e2e2e4` | `#252525` |
| border | foreground at 7% | white at 6% |
| muted-foreground | `#636368` | `#98989b` |
| brand | `#0071e3` | `#0a84ff` |
| brand-foreground | `#ffffff` | `#ffffff` |
| positive | `#248a3d` | `#30d158` |
| negative | `#d70015` | `#ff453a` |
| warning | `#c93400` | `#ff9f0a` |
| ring | brand at 55% | brand at 60% |
| button, top to bottom | `#e6e6e6` to `#ffffff` | `#ababab` to `#ffffff` |
| button hover | `#eeeeee` to `#ffffff` | `#c2c2c2` to `#ffffff` |
| button-secondary | `#e2e2e2` to `#ececec` | `#1d1d1d` to `#262626` |
| button-secondary hover | `#dadada` to `#e4e4e4` | `#242424` to `#2d2d2d` |
| button-foreground | `#111111` | `#111111` |
| button-edge | black at 10% | white at 50% |
| button-shadow | none | 0 2px 2px, black at 10% |

The neutrals are given in the source as OKLCH and converted here to sRGB.

- Tints used six times or more, each its own variable: foreground at 3, 4,
  5, 6, 7, 8, 10, 12, 14 and 15%; brand at 10, 12, 15 and 20%; negative at
  10, 15 and 25%; positive at 15%; warning at 15 and 20%. Rarer ones are
  added when a component needs them.
- Spacing, in pixels: 0, 2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 32, 36, 40.
- Radius: 4, 8 (sm), 10 (md), 12 (lg), 16 (xl and 2xl), 22 (shell), 24,
  full.
- Type sizes: 9, 10, 11, 12, 13, 14, 15, 16, 18, 20 and 24px, regular and
  medium. Line height is 16 for 12px, 20 for 14px, 28 for 18 and 20px, 32
  for 24px, and 1.5 times the size for the rest. Labels are 11/16 medium,
  capitals, spaced 6%. Mono is used at 10 to 13px.

## Pages

Three utility pages, then one page per category of
`docs/COMPONENT-CATALOG.md`. The reference library has 90 components; the
base elements below are built first because the others import them.

| Page | Done | Remaining |
|---|---|---|
| Cover | Nothing | Name, description, status, link to these docs |
| Foundations | Nothing | Four variable collections (primitives, colour with light and dark, size, type), text styles, the button shadow, swatches and type specimens |
| Icons | Nothing | One base component per icon the components use (about 150), at 16px |
| Buttons and actions | Nothing | Button and icon button (4 variants, 2 sizes, 6 states), spinner, action menu |
| Text entry | Nothing | Text field, match field, rewrite field, composer |
| Choice controls | Nothing | Checkbox, radio and switch, segmented control, range slider, select field, model picker |
| Date and time | Nothing | Date field, slot picker |
| Forms and settings | Nothing | Form card |
| Menus, overlays and notices | Nothing | Tooltip, popover panel, modal sheet, toast stack |
| Navigation | Nothing | Tab panels, conversation list |
| Layout and containers | Nothing | Shell, panel, inset, icon tile and shell header, disclosure, empty state, result carousel |
| Data display | Nothing | Status pill and tag, key hint, avatar, code block, terminal output, data table, structured-data viewer, source list, attachment preview |
| Progress and loading | Nothing | Loader, loading skeleton, progress bar, tick gauge |
| Motion and decoration | Nothing | Rolling number |
| Charts and metrics | Nothing | Chart card, stat grid and the chart types |
| Conversation | Nothing | Chat thread, user and streaming messages, prompt suggestions, response feedback, message branches, voice session, artifact panel |
| Approval and review | Nothing | Confirmation card, approval queue, agent question, file changes, impact map |
| Run status | Nothing | Agent status, run trace, tool call block, checkpoint timeline, background agents |
| Agent maps and flow diagrams | Nothing | Tool call graph |
| Timelines and schedules | Nothing | Deploy timeline, lap timer |
| Usage, cost and code maps | Nothing | Usage summary, rate limits, context meter |
| Boards and queues | Nothing | Handoff inbox, inbox clean-up |
| Onboarding, integrations and billing | Nothing | Connected servers, memory panel, support widget |

The page each reference component belongs on is a first sorting by what the
component does; the catalog lists this repository's own names, which differ.
Check it against the catalog's origin table before building past the base
elements.

## Next step

With a working write login: build Foundations, then Icons, then the base
elements in this order: shell, panel, inset and icon tile; button and icon
button; status pill and tag; key hint; tooltip; text field; segmented
control; progress bar; loader; avatar; empty state.
