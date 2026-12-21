---
name: analytify-prototype
description: "Plan, build or review Analytify Figma components, wireflows, responsive variants, prototype interactions and handoff."
---

# Figma prototyping

Start with [the project plan](../../../docs/explanation/design.md) and the actual material under review. Treat examples as illustrative.

1. State the question. Use sketches for competing paths, a wireflow for navigation, an interactive prototype for feedback or a detailed instance for type and contrast. Match fidelity to what must be learned.
2. Inspect the active file and existing main components before adding variants. Use Auto Layout with deliberate content sizing, stretching and wrapping. Use text properties for content, booleans for optional parts, swaps for icons and variants for meaningful states. Bind palettes and backgrounds to separate variable collections. Reuse language variables where present.
3. Link the main path, cancellation, back, empty state and recoverable error. Use transitions only to explain a change. Provide a reduced-motion alternative. Check that overlays close and repeated actions do not strand the user.
4. Test from the intended start frame. Change the theme, replace a short label with a long one and revisit an expanded row. Check for detached instances, nested mode overrides and stale sample text.

For a ranking row, keep cover navigation separate from row expansion. Record each trigger, destination, state that survives Back and which details the runtime must handle. Report what was actually clicked and what still needs device testing. A prototype cannot establish screen reader behaviour.

## Sources

Course basis (PDF page numbers where given) — UEN Prototyping pp. 8–13, 19–26, 41–51, 69–74. Design und Prototyping mit Figma pp. 13–22, 25–35, 40–42, 47–56.

[Figma · Auto layout](https://help.figma.com/hc/en-us/articles/360040451373-Guide-to-auto-layout) · [Figma · Variables](https://help.figma.com/hc/en-us/articles/15339657135383-Guide-to-variables-in-Figma)
