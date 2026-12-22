---
name: analytify-visual-design
description: "Design or review Analytify colours, themes, typography, spacing, responsive layout and visual hierarchy in Figma or Dioxus."
---

# Colour and layout

Start with [the project plan](../../../docs/explanation/design.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Treat slide layouts, font counts, spacing scales and sample widths as starting points. Judge alternatives by readability, task completion and accessibility on the actual device. A difference from a slide alone is no reason to flag a design.

Start with what the user must recognise at a glance. Identify one main action and a reading order before picking colours. Use proximity to join related data, extra separation between groups and consistent shapes for equivalent actions. Reserve strong contrast for meaning.

## Colour and type

- Follow the current design document. Resolve semantic roles against the actual background for every state, including hover, selection, focus, errors and charts. Keep palette and neutral background independent. Check every active palette and background combination. Inspect the shared component and its variable bindings before changing individual screens. Fix an incorrect binding at the component or a failing role in the scheme, then check other uses of that role.
- Measure foreground against the composited surface, including overlays. Compare unrounded contrast to 4.5:1 for normal text and 3:1 for large text. Check essential control boundaries and graphical details at 3:1 against adjacent colours. Test focus on both the control and the surrounding surface. Include labels, shapes or patterns alongside colour.
- Start with one type family and a compact hierarchy for heading, content and supporting text. Use tabular numbers for ranks if available. Allow font scaling, wrapping, translated labels and a missing cover. Never sacrifice the key value to keep a decorative element.

## Layout check

Use existing spacing tokens. If exploring a new layout, try 4/8/16/24 logical units as a starting scale. Use Flexbox for a row and Grid for aligned columns. Let the container decide when details fit alongside the list. Keep the reading and keyboard order intact.

At 320, 390, 600, 1024 and 1440 widths and between them, try a three-digit rank, long title, artist and change. Move the change below the title before clipping content. Check bottom navigation, keyboard and safe areas. Change theme with a song expanded.

Return measured pairs, affected modes, width, proposed role or layout change and outstanding checks. Never infer measured contrast from a screenshot alone.

## Review the shared design

Use glass sparingly on navigation and controls. Check the final text over the busiest backdrop, including dots behind glass. Aim for 7:1 for normal text and 4.5:1 for large text. Report failures separately from the AA minimum below. Keep the cover and label in one bordered card. Use one panel with dividers for related rows. Check Normal tiles and Compact rows with the same data and one device-wide preference. Verify two, three and four items, wrapping and aligned group headings.

## Scale and rendering cost

Review [adaptive layout and drawing](../../../docs/explanation/design.md#layout-at-any-size). Use container space and content to choose layout. Test between reference sizes, on split and ultrawide windows, and with zoom. Prefer simple vectors and computed geometry for scalable decoration. Size real artwork for the display. Compare frame times and memory with glass on, reduced and off. Record evidence in the versioned UX review.

## Sources

Course basis (PDF page numbers where given) — UEN Design Principles & Patterns pp. 6–29 on perception and grouping. Prototyping pp. 53–68 on colour, type and grids. Design und Prototyping mit Figma pp. 35–39. WDP3 CSS pp. 74–89, 105–110.

[W3C · Text contrast](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) · [MDN · Grid accessibility](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Accessibility)

[Apple · Materials](https://developer.apple.com/design/human-interface-guidelines/materials) · [Apple · Sheets](https://developer.apple.com/design/human-interface-guidelines/sheets) · [Nielsen Norman Group · Glassmorphism](https://www.nngroup.com/articles/glassmorphism/) · [Nielsen Norman Group · Cards](https://www.nngroup.com/articles/cards-component/)
