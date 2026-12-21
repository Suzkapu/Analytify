---
name: analytify-statistics
description: "Define or review Analytify metrics, ranking comparisons, playlist analysis, genre bars and accessible chart interpretation."
---

# Statistics and charts

Start with [the project plan](../../../docs/reference/features.md) and the actual material under review. Use course material as guidance. Check dated advice against current project decisions, applicable standards and evidence from the task.

Write the question and define the unit, source, sample, time zone, window, inclusion rule and denominator. Distinguish individual plays, distinct tracks, playlist entries and ranking snapshots. Verify the source permits the proposed use before working with real data.

- Treat ranks as ordered positions. Show #1 at the top. Earlier rank minus current rank gives places climbed. A move from #18 to #6 says nothing about play count. Filtering keeps original ranks.
- Separate a missing snapshot, an item outside a complete list, zero plays and a partial load. Leave gaps on a time axis. Match period and account before comparing. Keep capture date distinct from the period covered.
- For durations distinguish typical from total. Compare median and mean on 2, 3 and 25 minutes. The median is 3 and the mean 10. Identify outliers without silently discarding them.
- Use bars for category comparisons, lines for ordered observations and histograms for numeric intervals. For multi-genre artists specify how membership is counted. If percentages overlap, do not imply they partition a whole.
- In the planned genre view 28% and 14% can occupy full and half width relative to the leader. Label actual percentages and explain the relative scale. Handle a zero maximum without dividing.

Return the metric definition, a hand-calculated example, missing-data behaviour and a readable table or summary for the chart.

## Sources

Course basis (PDF page numbers where given) — MAS3 Deskriptive Statistik notes on scales, location, dispersion and chart choice. UEN Prototyping pp. 53–68.

[NIST · Measures of location](https://www.itl.nist.gov/div898/handbook/eda/section3/eda351.htm) · [W3C · Complex images](https://www.w3.org/WAI/tutorials/images/complex/)
