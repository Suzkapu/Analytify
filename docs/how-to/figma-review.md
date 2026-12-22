# Login and Stats review · 22 December 2026

[Open either Login flow](../explanation/design.md#try-the-figma-prototype). The checks cover the Figma player in a desktop browser, including its 402 × 874 mobile frame. All data is simulated.

## Repeat the interaction checks

- Cycle through the five accents on Login and connect. Stats keeps the colour. Check the mobile menu, More and Settings.
- Select Genres on mobile. Switch to Light and Compact, open rank four and close the sheet. Switch back to Dark and Normal. The search hint should read “Genre suchen” and the marker should stay at rank four.
- Select Artists on desktop, then rank three. Choose Ash and Compact. Check that the selected row and the falling chart refer to June. Try another rank and switch back to tiles.

These paths worked in the player after the changes. The active background, category and density now have a short line. The selected rank has a vertical marker. First place keeps its larger layout. Change the shared glass effects under Analytify / Glass in Figma. Controls, floating navigation and content have separate styles.

## Contrast check

Compare resolved foreground colours with the pixels under each label in a Figma export at design size. Set text opacity to zero on temporary copies so layout and glass remain in place. Sample the inner text area, excluding the outside pixel on either side and three pixels at the top and bottom. Cap the sampled width for expanding labels. Use the lowest contrast in each region and a conservative [7:1 text threshold](https://www.w3.org/TR/WCAG22/#contrast-enhanced).

| Scope across five palettes and four backgrounds | Sampled regions | Findings |
| --- | ---: | --- |
| Mobile Stats, tiles | 740 | A dot touched the clock sample in 20 variants. Move dots away from text. |
| Desktop Stats, compact list | 1,000 | A nested shadow affected the artist in Light. A chart guide crossed the rank sample in Ash. Remove both. |
| Shared Login, status and appearance components | 320 | All samples met the threshold. |
| Retest of the clock and rank panel after fixes | 220 | All samples met the threshold. Minimum 8.58:1. |

The lowest remaining measured ratio was 7.0667:1 for Iris on Onyx, including the primary action and badge text. The retest used the affected components. It did not repeat every original frame. These are sampled backgrounds, not individual glyph measurements.

Thirty sampled click targets in the component library measured at least 44 × 44 design units. Recheck [target size](https://www.w3.org/TR/WCAG22/#target-size-enhanced) at runtime. Check keyboard navigation, modal focus and Escape, screen readers, text scaling, reflow, control boundaries, reduced transparency and motion on supported devices. The prototype review cannot establish WCAG AAA conformance.
