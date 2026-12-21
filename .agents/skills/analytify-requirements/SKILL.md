---
name: analytify-requirements
description: "Turn Analytify feature ideas, workflows and milestone changes into user goals, acceptance cases and explicit decisions."
---

# Feature planning

Start with [the project plan](../../../ROADMAP.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

1. Read the relevant feature description and milestone. Identify the actor, setting, goal, starting data and observable outcome. Separate observed needs from hypotheses. Use a behaviour-based persona only when evidence warrants it.
2. Write the scenario without controls first. Then map entry → action → feedback → return. Include cancellation, missing data and a service outage when relevant. Remove steps that do not change a decision or protect data.
3. Identify the smallest useful patch and the conditions for closing its minor milestone. Check which permissions, devices, stored data and services are necessary. Mark provider restrictions and unresolved decisions explicitly.
4. For each critical goal give preconditions, action, expected result and evidence needed. Ask only about choices that materially change that result.

## Example

A returning listener wants to see whether a song moved up. With only one saved date, show the current rank and why comparison is unavailable. With two dates for the same period, compare the actual dates. A move from #18 to #6 is up 12 even after filtering.

Return the scenario, acceptance cases and remaining decision with a recommendation. Keep planned and observed behaviour separate.

## Sources

Course basis (PDF page numbers where given) — SPE1, SPT Foliensatz Master pp. 167–169 on goals and solution space. SYP UE 2.4, Abnahmetestfallbeschreibungen p. 3 on preconditions and validation. UEN3 Study Phase pp. 6–19, 23–24, 36–39, 47.

[GOV.UK · User stories](https://www.gov.uk/service-manual/agile-delivery/writing-user-stories)
