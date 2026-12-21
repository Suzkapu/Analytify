# How should Stats feel to use?

Start with a list you can search. If you know the song, you should be able to find it, see where it was last week and get back to the same spot without leaving the list.

## First screen

Use the expandable list from direction 07 in the [Discovery Lab](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=44-985) as the starting point. Borrow the before and after labels from 12 and the rank history from 13. This is a proposal for the next prototype.

Read the screen from top to bottom.

1. **Stats** with the last successful update. If offline, show the date of the saved data here.
2. **Songs · Artists · Genres**. Keep the same controls when switching.
3. **4 weeks · 14 May · Compare**. Only show the second date when comparing.
4. **Search** followed by the ranking. Keep the first results visible on a phone.
5. **Rank, cover, title and artist**. Put the change beside the rank or below the title if space is tight. Let long titles wrap.
6. **Expanded song** with “Up 12 places, from #18 to #6”, the graph and an option to read the values by date. Close it in place.

Keep the cover poster and large typography from 08 and 10 as ideas for a separate recap. A returning user looking for #87 should get to the list immediately.

## Use the same actions everywhere

- the row opens details, the picture opens Spotify. Give both a separate keyboard action and accessible name
- start Compare and Share on the playlist itself. Use Private sharing to manage access afterwards
- keep search, sorting and filters close to the list they change. Show the active filter even when there are no results and make it easy to clear
- distinguish loading, no entries, no matches, unavailable data and a failed refresh. Keep the last good result with its date and offer retry
- show progress only when the total is known. Keep large lists usable while more songs load
- give dialogs a title, start focus on a safe action, allow closing with Escape and return focus to the control that opened them

## Shared Figma components

Use the current design system as the starting point. Course examples can help explain grouping, hierarchy and contrast. Revisit their visual choices when the content, devices or platform conventions change.

| What changes? | Where to change it |
| --- | --- |
| The accent across the app | Edit the shared colour variable for the affected mode. |
| Padding on every button | Edit the main button component. Keep instances linked. |
| One button’s label, icon or tone | Set its component properties. The tone uses the theme’s colour roles. |

Check the result in Stats and another screen that uses the same component. Verify that shared changes reach nested instances while their labels remain intact. Check for local overrides and pending library updates if a screen still shows the old design.

## Appearance

Use one mobile design for Android and iOS. Respect the platform’s safe areas, keyboard and back gesture. Add space for details beside the list on wider screens when both still fit.

- start with **Spotify + Dark**. Use Spotify green `#1ED760` as the starting colour for the palette
- choose Spotify, Evergreen, Ember, Ocean or Iris independently of Light, Ash, Dark or Onyx. Keep backgrounds neutral. Ash is lighter than Dark and Onyx is black
- use the active colour scheme for every UI colour, including icons, charts, focus, shadows, gradients, overlays and disabled states. Define values centrally and use named roles everywhere else
- add a missing role to the scheme and check it in all 20 combinations. Keep individual colour values out of user settings
- changing appearance must keep the selection, search, scroll position and focus
- aim for WCAG AA with at least 4.5:1 for normal text and 3:1 for large text and relevant controls. Always include a symbol, label or pattern where colour carries meaning

### Glass and motion

Keep the background neutral. Use a subtle translucent surface and a fine edge on navigation and controls. Keep text and rankings easy to read over every surface. Use opaque surfaces when transparency is reduced. See [Apple’s material guidance](https://developer.apple.com/design/human-interface-guidelines/materials) and [Nielsen Norman Group on glassmorphism](https://www.nngroup.com/articles/glassmorphism/).

Let a few small accent dots drift behind the interface, including behind glass panels. Keep text, badges and controls legible throughout the movement. Use one shared panel with subtle row dividers for each list, including friends, requests, rankings, plays and playlists. Keep requests above active shares.

### Cards and headings

- Give standalone items and groups the same fine outline and corner radius. Keep a playlist cover and its title inside one card with a single activation target. Use the same treatment for each source in Compare. Give grouped rows a shared outline and internal dividers. Leave page titles and explanatory text free of borders.
- Put **Add friend** beside the contact count in the Friends list header on both layouts. Keep Accept and Decline with the incoming request. Let the header wrap when text grows.
- Use a semibold title on a stable surface below the cover. Give secondary details a quieter colour with at least 4.5:1 contrast for normal text. Allow long titles to wrap. Keep the action and label together as the card grows.

See [Apple on typography](https://developer.apple.com/design/human-interface-guidelines/typography), [Apple on toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars) and [Nielsen Norman Group on cards](https://www.nngroup.com/articles/cards-component/).

### Startup

On a cold start, centre the large A in the selected accent. A single bolt enters from the top, follows the open line in the symbol and lands about a third of the way across the bottom. Adjust its angle to the viewport. The upper trail fades before impact. Briefly brighten the surrounding surface at impact, then let equaliser bars rise from the bottom and settle as the pulse spreads out from the strike.

Use a static mark with reduced motion or reduced flashing. Skip the effect on resume. Let people disable decorative motion and avoid delaying a ready screen. Login remains the first interactive screen on a new device.

### List controls

- Open song details in an [expandable sheet](https://developer.apple.com/design/human-interface-guidelines/sheets) on narrow screens and beside the ranking on wide screens. Closing restores focus and position.
- Put [removable search tokens](https://developer.apple.com/design/human-interface-guidelines/search-fields) beside the query. [Update local results immediately](https://www.nngroup.com/articles/applying-filters/) and keep active filters visible when nothing matches.
- Show the current sort order on a [pull-down button](https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons). Offer Undo in a [snackbar](https://www.nngroup.com/articles/ui-elements-glossary/) for reversible changes. Keep the sort menu available after the message disappears.
- Use [expandable questions](https://www.nngroup.com/articles/accordions-on-desktop/) within legal topics. Let people read more than one answer at a time.

### Compact mode

Use large tiles for grouped choices by default. **Settings → Appearance → Compact mode** switches tile groups to lists on this device. Keep group names, order, actions, current values, focus and scroll position. Keep text scaling and touch targets usable in both modes.

Group related settings by task. On wide screens, align neighbouring headings and give the tile groups below them the same total height. Let the tallest content set the height for each band. Two tiles can fill the height of four in the next group. Start the next heading below both groups.

For three tiles, place one tall tile beside two stacked tiles. Preserve reading and keyboard order. Reflow when permissions, text size or available width change. A single tile spans the row. When groups stack on a phone, let each use its natural height. Fall back to a single column when the labels need more room. Apply these rules to Settings and Legal & Privacy.

Apply the same preference to mobile playlists, with a view switch beside the active filter. Desktop playlists always use rows. Keep rankings and listening history in order in both modes. See the [screen map](../reference/screens.md#mobile-and-desktop).

## Logo and wordmark

The standalone A is the app symbol. In the wordmark it is the first letter of Analytify. Use the supplied wordmark artwork wherever the full name is shown.

| Asset | Preview |
| --- | --- |
| [Symbol](../assets/brand/symbol.svg) | <img src="../assets/brand/symbol.svg" alt="Analytify A symbol" width="64"> |
| [Wordmark](../assets/brand/wordmark.svg) | <img src="../assets/brand/wordmark.svg" alt="Analytify" width="240"> |
| [Mobile Light](../assets/brand/mobile-light.svg) | <img src="../assets/brand/mobile-light.svg" alt="Dark green A on white" width="64"> |
| [Mobile Dark](../assets/brand/mobile-dark.svg) | <img src="../assets/brand/mobile-dark.svg" alt="Bright green A on charcoal" width="64"> |

- In the app, use the active palette's foreground accent for the symbol and wordmark. Resolve that role against the current surface. Both transparent SVGs use one fill for the entire design, so the colour can change with the selected appearance.
- Use the default palette green `#1ED760` for the GitHub artwork and repository documentation.
- Use the standalone A for the mobile launcher. The Light reference uses `#08783A` on white and the Dark reference uses `#1ED760` on charcoal `#151515`. These are design previews. When packaging Android and iOS, prepare light and dark assets using the platform's launcher icon options and check the mark against the platform masks at small sizes.

## Next design checks

The previous Figma review recorded 37 colour pairs across 20 combinations. These measurements describe the reviewed designs. Repeat them when the components change.

| Previous finding | What to try |
| --- | --- |
| The inner focus ring missed 3:1 on all 20 primary and destructive fills. The lowest ratios were 1.22:1 and 1.05:1. | Move the ring outside with a gap. Check scroll edges, dialogs and tinted surfaces. |
| The chart colours missed 3:1 against each other in 17 combinations. | Label the lines directly and use different markers and line patterns. |
| The two ranking rows overlap in purpose. | Compare [Ranking](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=4-30) and [Ranked Row](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=25-113) with the same long title, missing cover and expanded details. Keep one shared row. |

Use shared assets with editable labels, icons and states. Check that changing variants keeps the content and that nested instances follow the parent theme. Check the imported reference frame for a remaining fixed colour. Start with the button and ranking row. Record their reading order, minimum size, keyboard actions and what changes when space runs out.

Try the [walkthroughs](../how-to/test.md#feature-walkthroughs) at 320, 390, 600, 1024 and 1440 pixels and between those widths. Check the mobile keyboard, larger text, screen reader, reduced motion and focus order on the running app once available.
