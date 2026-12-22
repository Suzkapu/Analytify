---
name: analytify-accessibility
description: "Audit Analytify screens and interactions for accessibility, keyboard use, WCAG 2.2, touch, assistive technology and reflow."
---

# Accessibility review

Start with [the project plan](../../../docs/reference/platform-support.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Identify the surface first. Apply WCAG 2.2 AA criteria to web content, and test operating system accessibility conventions on each native target. State whether the evidence is a mockup, markup, running app or physical device.

- Perceivable. Check text alternatives, meaningful labels, colour-independent status and contrast. At 200% text size and at 320 CSS pixels wide, verify reading and operation without losing actions. Note genuine two-dimensional exceptions separately.
- Operable. Walk Tab and Shift+Tab, activation, dismissal and focus return. Check focus is visible and not entirely hidden by sticky controls. For modal dialogs move focus inside, keep Tab inside, support Escape and return focus logically. Provide alternatives to drag-only gestures.
- Check web pointer targets against 24 × 24 CSS pixels or a documented WCAG 2.5.8 exception, including the spacing rule. Prefer larger touch areas for frequent actions. Keep the cover link separate from the expand button.
- Understandable. Show errors next to the affected input, preserve valid values, explain recovery and confirm destructive actions.
- Robust. Prefer native semantic controls. Inspect accessible name, role, value and expanded state. Announce loading completion or failed refresh once without moving focus. Read chart values without relying on tooltips.

Example: open Compare by keyboard, pick a date, close the picker and check that focus returns to Compare and the new range is announced.

Report criterion, steps, expected and observed result, device and retest. Mark untested assistive technologies explicitly. Automated scans alone cannot establish conformance.

## Reflow across layouts

Run the [boundary checks](../../../docs/how-to/interaction-checks.md#find-layout-failures-between-reference-sizes). Resize while details have focus and while the keyboard is open. Verify one accessible representation, intact reading order and no lost actions at 200% text and 400% web zoom. Test reduced motion and opaque materials with the same task.

## Sources

Course basis (PDF page numbers where given) — UEN3 Evaluation & Accessibility pp. 61–74. WDP3 HTML pp. 61–70 on semantics, accessibility and tab order.

[W3C · WCAG 2.2](https://www.w3.org/TR/WCAG22/) · [W3C · Target size](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) · [W3C · Modal dialog](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/)
