---
name: analytify-prototype
description: "Plan, build or review Analytify Figma components, wireflows, responsive variants, prototype interactions and handoff."
---

# Figma prototyping

Start with [the project plan](../../../docs/explanation/design.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

1. State the question. Use sketches for competing paths, a wireflow for navigation, an interactive prototype for feedback or a detailed instance for type and contrast. Match fidelity to what must be learned.
2. Inspect the current file, library and existing components. Treat lecture screenshots and tool instructions as examples that may have aged. Adapt the layout to the actual content with Auto Layout, wrapping and deliberate sizing.
3. Link the main path, cancellation, back, empty state and recoverable error. Use transitions only to explain a change. Provide a reduced-motion alternative. Check that overlays close and repeated actions do not strand the user.
4. Test from the intended start frame. Change the theme, replace a short label with a long one and revisit an expanded row. Check for detached instances, nested mode overrides and stale sample text.

For a ranking row, keep cover navigation separate from row expansion. Record each trigger, destination, state that survives Back and which details the runtime must handle. Report what was actually clicked and what still needs device testing. A prototype cannot establish screen reader behaviour.

## Change a shared design once

- Reuse the main component through linked instances. Change shared structure, spacing and interaction states at the source. Keep intentional differences in component properties such as label, icon swap, visibility and variant. Reuse language variables where present.
- Bind fills, strokes, icons and focus indicators to semantic colour variables. Keep palette and background modes independent. A button can expose a tone such as Primary or Destructive while the theme defines the actual colours.
- Check where a change belongs. If all buttons need more padding, edit the main button. If the accent colour changes across components, update its shared variable. If only one action needs another label, edit that instance’s text property.
- Verify representative instances on two screens and in a nested component. Switch modes, check that the shared change propagates and confirm local labels and icons survive. Investigate detached copies, overrides and pinned modes before resetting anything.
- For a published library, distinguish changes in the source file from updates applied in consuming files. Report pending library updates. Publishing requires its own authorisation.

## Review the shared design

Start with the [two Login flows](../../../docs/explanation/design.md#try-the-figma-prototype). Keep reference images on 01, main components and variables on 00 and linked screen instances on 02. Reuse one layout per structure and one panel with properties for copy changes. Check the phone at 402 × 874, then resize and check the wide layout. Exercise every palette, both densities and a category change. Preserve selection when changing density. Record simulated actions and unlinked destinations explicitly.

## Sources

Course basis (PDF page numbers where given) — UEN Prototyping pp. 8–13, 19–26, 41–51, 69–74. Design und Prototyping mit Figma pp. 13–22, 25–35, 40–42, 47–56.

[Figma · Auto layout](https://help.figma.com/hc/en-us/articles/360040451373-Guide-to-auto-layout) · [Figma · Variables](https://help.figma.com/hc/en-us/articles/15339657135383-Guide-to-variables-in-Figma) · [Figma · Component properties](https://help.figma.com/hc/en-us/articles/5579474826519-Explore-component-properties) · [Figma · Main components](https://help.figma.com/hc/en-us/articles/360038665934-Edit-main-components)

[Apple · Materials](https://developer.apple.com/design/human-interface-guidelines/materials) · [Apple · Sheets](https://developer.apple.com/design/human-interface-guidelines/sheets) · [Nielsen Norman Group · Glassmorphism](https://www.nngroup.com/articles/glassmorphism/) · [Nielsen Norman Group · Cards](https://www.nngroup.com/articles/cards-component/)
