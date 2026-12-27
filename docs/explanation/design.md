# One interface across Analytify

Use the menu sketches as visual references and the [screen map](../reference/screens.md) for current behaviour. When the two differ, follow the written decisions. The [earlier Figma study](#try-the-figma-prototype) illustrates individual interactions. Build shared controls with real text and data.

## How to read the sketches

| Study | Keep or change for the next review |
| --- | --- |
| 01–03, 14 | Give Login more depth. Show Stats before selection, with details and after dismissal. Use 14 for the phone sheet. Move History controls above the plays. |
| 04–06, 11 | Keep playlist filters, pending requests and compact actions. Show how space returns to the collection after the last request. Offer View on both devices. |
| 07–08 | Show where each song came from. Read recommendations before standings on both devices. |
| 09–10, 12–13, 15–18 | Retain grouped settings, readable legal topics, removable filters, sorting and Undo. Add song count to sorting. |
| 19–23 | Use 19A as a page on both sizes. Fold the access summary into setup. Distinguish reconnect, pairing and adding an account. |
| 24–29 | Use 24B on phones. Anchor desktop controls to the top bar. Reuse one calendar. Put earlier rankings inside details. |
| 30–34 | Review artist tiles and rows, genre totals and previous values, repeated plays and coverage. |
| 35–46, 62–66 | Keep the playlist visible during drill-down. Use one share action for an invite. Retain the comparison waiting room and readiness checks. |

## Shared layout

Build each screen from the same navigation, heading and actions, local controls, content and optional detail. A feature supplies labels, icons, data and available actions. Keep spacing, radii, type, material and interaction states in shared components. Changing the bell or a card edge once should change every instance. Keep the same reading order when columns collapse.

## Layout at any size

Treat 402 × 874 and 1320 × 944 as review examples. Design for the usable space of each container after safe areas, system bars, keyboard, hinges, margins and neighbouring content. A narrow desktop window can need a phone layout. A tablet in landscape can fit details beside a list. Keep mouse, touch and keyboard usable together.

- Let Grid and Flexbox wrap real content. Use intrinsic widths, relative type, bounded fluid spacing and container queries where supported. Provide a working single-column fallback. Keep text readable on ultrawide monitors with a maximum line length. Give the extra width to useful columns or margins.
- Calculate how many cards fit from available width, minimum readable card width and gap. A starting rule is `max(1, floor((width + gap) / (minimum + gap)))`. Let a single card shrink to the container and grow in height. Preserve meaningful order and the [settings group rules](#compact-mode). Test the actual longest label before choosing a threshold.
- Show side details only when list minimum + gutter + detail minimum fit together. Otherwise use a sheet. Wrap secondary actions before hiding them in an anchored menu. On short screens let content scroll and keep the focused control visible. No fixed-height text boxes, scaled screenshots or clipped controls.
- Rotate, resize, open a keyboard, change text size and move between displays with different pixel densities during the same task. Retain the selected item, filters, focus, scroll anchor and draft. Keep controls clear of any reported fold or obstruction.

### Drawing the interface

| Element | Preferred representation | Cost control |
| --- | --- | --- |
| A, icons, lines and charts | Reusable SVG paths with a viewBox, theme roles and accessible labels. Generate chart geometry from the visible data and available space. | Keep path complexity bounded. Provide exact values as text. Avoid separate artwork for every resolution or palette. |
| Glass, edges, reflections, dots and startup effects | CSS gradients, radii, masks and bounded vector geometry. Use stable relative coordinates. Share the same material tokens across screens. | Limit blurred area and moving layers. Recompute geometry on size or data changes. Prefer opacity and transforms for motion. Pause hidden effects. |
| Album art and photos | Preserve source proportions and use permitted raster variants close to rendered size times pixel density. Reserve space before decoding. | Bound decoded memory, load visible items first and discard unused variants. Keep placeholders stable. Avoid fetching an original for every thumbnail. |

Profile on a modest phone and high-density desktop. Compare scrolling, selection and live resize with glass on, reduced and off using the same fixture. Record frame times, dropped frames, peak memory, image bytes, paint area and idle activity. At 60 Hz a frame has about 16.7 ms, at 120 Hz about 8.3 ms for all work combined. Measure before setting device budgets. If effects compete with input, reduce animated dots, simplify blur and use an opaque tinted surface. Keep controls, contrast and focus intact. Respect reduced motion and transparency from the first frame.

Review [Apple layout](https://developer.apple.com/design/human-interface-guidelines/layout), [Android adaptive layouts](https://developer.android.com/develop/ui/compose/layouts/adaptive/support-different-screen-sizes), [container queries](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Containment/Container_queries), [responsive images](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Responsive_images), [animation costs](https://web.dev/articles/animations-guide) and [WCAG reflow](https://www.w3.org/WAI/WCAG22/Understanding/reflow.html).

## Stats before and after selection

Start without a selection or an empty details column. Give first place more space in the same ranking. Someone looking for #87 should be able to search immediately.

Read the screen from top to bottom.

1. **Stats** with the last successful update. If offline, show the date of the saved data here.
2. **Songs · Artists · Genres**. Keep the same controls when switching.
3. **4 weeks · 14 May · Compare**. Only show the second date when comparing.
4. **Search** followed by the ranking. Keep the first results visible on a phone.
5. **Rank, cover, title and artist**. While comparing, put the change beside the rank or below the title if space is tight. Let long titles wrap.
6. After selecting a title, show **Song details** with “Up 12 places, from #18 to #6”, the graph and an option to read the values by date. Close the sheet or side panel to return to the same song.

## Use the same actions everywhere

- the row opens details. A linked song cover, playlist, album, artist or user picture opens the matching Spotify page everywhere, including search, recommendations and comparisons. Use separate sibling actions with names like “Details for Uferlicht” and “Open Uferlicht in Spotify”. Avoid a duplicate Open artist button
- give every actionable target a pointer cursor. On image hover or keyboard focus draw an accent outline without moving content. Keep equivalent touch actions. Only link verified, permitted targets. Leave placeholders and private or unrelated identities unlinked. A small external indicator on large images remains an option to review
- start Compare and Share on the playlist itself. Use Private sharing to manage access afterwards
- keep search, sorting and filters close to the list they change. Show the active filter even when there are no results and make it easy to clear
- distinguish loading, no entries, no matches, unavailable data and a failed refresh. Keep the last good result with its date and offer retry
- show progress only when the total is known. Keep large lists usable while more songs load
- give dialogs a title, start focus on a safe action, allow closing with Escape and return focus to the control that opened them

## Appearance

Use one mobile design for Android and iOS. Respect the platform’s safe areas, keyboard and back gesture. Add space for details beside the list on wider screens when both still fit.

- start with **Spotify + Dark**. Use Spotify green `#1ED760` as the starting colour for the palette
- choose Spotify, Evergreen, Ember, Ocean or Iris independently of Light, Ash, Dark or Onyx. Keep backgrounds neutral. Ash is lighter than Dark and Onyx is black
- use the active colour scheme for every UI colour, including icons, charts, focus, shadows, gradients, overlays and disabled states. Define values centrally and use named roles everywhere else
- add a missing role to the scheme and check it in all 20 combinations. Keep individual colour values out of user settings
- changing appearance must keep the selection, search, scroll position and focus
- target AAA text contrast of 7:1 for normal text and 4.5:1 for large text. Check essential control boundaries and chart marks at 3:1. Always include a symbol, label or pattern where colour carries meaning

### Glass and motion

Give Liquid Glass a visible edge against the neutral background. Increase depth first on the Login controls, navigation, active filter and open sheet. Use a soft rounded contour, a narrow neutral highlight along the illuminated edge and a short shadow below. Blur, darken and enrich what lies behind the glass, so that a cover under the navigation stays recognisable while the labels stay readable. Keep one material layer per control group. Leave the logo crisp.

| Shared role | Behaviour across palettes |
| --- | --- |
| Glass base and shadow | Derive opacity and depth from the background mode. On Light, separate with a darker edge. On Onyx, lift the upper edge. Keep text on a stable inner fill. |
| Tint and reflection | Borrow a little of the selected accent for the rim, the edges of cards and the first place. Fill the main action with the pure colour of the palette and dark text on it. Give the current choice a tint of it, lit from the top left, with a bright accent for its text. It looks the same in every bar, in the menu and on the settings button. Use the role `mark` for the logo, icons, lines and focus. It keeps the pure colour and needs 3:1, while the accent for text needs 7:1 and moves towards a brighter or darker tone. An Iris screen must lose every Spotify-green UI highlight. |
| Content surface | Let cards and lists cover about 70% of the dots behind them. They keep the colour of their role and never blur. Keep artwork true to source. Avoid broad coloured light pools and stacked blur. |
| Focus and selection | Draw an independent focus ring with a gap. Mark selection with a raised or tinted shape together with a bolder or coloured label, or with a check in menus, so a passing reflection cannot resemble a selection. |

If contrast fails, strengthen the inner fill first, then adjust the foreground role across the theme. Keep text and data still when light moves. With reduced motion, stop the dots and use immediate transitions. Keep text and rankings easy to read over every surface. Use opaque surfaces when transparency is reduced. See [Apple’s material guidance](https://developer.apple.com/design/human-interface-guidelines/materials) and [Nielsen Norman Group on glassmorphism](https://www.nngroup.com/articles/glassmorphism/).

Movement makes the material feel liquid:

- one highlight belongs to each navigation or segmented control. It stretches towards the new choice and settles there
- controls give way slightly while the finger is still down, within 0.1 seconds. Menus grow out of their button and sheets rise from the lower edge
- animate only position, size and opacity. The page stays usable from the first frame. A new page is fully visible within 0.2 seconds, menus and sheets within about 0.3
- never let every entry of a list report its own arrival with `onmounted`. In the installed apps each report stops the page until the app has answered. Use `Link` from `crates/ui`, because the one of the router does that too
- move whole layers of dots, never single ones, and move them pixel by pixel at rest. Every moving part needs graphics memory, and every changed frame needs power

Keep small accent dots visible behind every page, through cards, lists and glass. They lie in three depths. Every start scatters them anew by chance, with one dot per cell of a grid and room between neighbours, so that they never bunch up or leave a gap. While someone reads, every depth drifts slowly on its own way, which is also new on every start. Give the dots the pure colour of the palette through the role `dot`, not the accent for text. Every destination is another place in the same field, so changing pages sends the dots across most of the screen. Near dots travel furthest and the larger ones leave a short trail. Going back moves them the other way. Settings can switch them off. Keep text, badges and controls legible with a dot behind them. Use one shared panel with subtle row dividers for each list, including friends, requests, rankings, plays and playlists. Keep requests above active shares.

### Cards and headings

- Give standalone items and groups the same fine outline and corner radius. Keep a playlist cover and its title inside one card with separate actions for the image and the title. Use the same treatment for each source in Compare. Give grouped rows a shared outline and internal dividers. Leave page titles and explanatory text free of borders.
- Put **Add friend** beside the contact count in the Friends list header on both layouts. Keep Accept and Decline with the incoming request. Let the header wrap when text grows.
- Use a semibold title on a stable surface below the cover. Give secondary details a quieter colour with the same AAA target as primary text. Allow long titles to wrap. Keep the action and label together as the card grows.

See [Apple on typography](https://developer.apple.com/design/human-interface-guidelines/typography), [Apple on toolbars](https://developer.apple.com/design/human-interface-guidelines/toolbars) and [Nielsen Norman Group on cards](https://www.nngroup.com/articles/cards-component/).

### Startup

On a cold start, a single lightning strike follows the open line through the A. The border lights up once and stays charged while the app gets ready. Use the same theme accent for the mark, bolt, outline, bars and dots. See [startup and login](../reference/startup.md) for timing, colour references, reduced motion and the planned move into the destination wordmark.

### List controls

- Open song details in an [expandable sheet](https://developer.apple.com/design/human-interface-guidelines/sheets) on narrow screens and beside the ranking on wide screens. Closing restores focus and position.
- Put [removable search tokens](https://developer.apple.com/design/human-interface-guidelines/search-fields) beside the query. [Update local results immediately](https://www.nngroup.com/articles/applying-filters/) and keep active filters visible when nothing matches.
- Show the current sort order on a [pull-down button](https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons). Offer Undo in a [snackbar](https://www.nngroup.com/articles/ui-elements-glossary/) for reversible changes. Keep the sort menu available after the message disappears.
- Use [expandable questions](https://www.nngroup.com/articles/accordions-on-desktop/) within legal topics. Let people read more than one answer at a time.

### Compact mode

Use one device preference in **Settings → Appearance**. Normal shows large tiles by default. Compact shows the same items as list rows. Apply the choice immediately to every inheriting collection, including the next screen opened. Remember it on this device. Keep group names, order, actions, current values, focus and scroll position. Keep text scaling and touch targets usable in both modes.

Under **Appearance → Layout by feature**, choose **Use default**, **Normal** or **Compact** per feature. The View control beside the bell opens these same choices on mobile and desktop. Show the effective value, e.g. “Compact · device default”. A local choice updates the feature override only. Reset returns to the current global value.

On a phone, Normal shows as many cards per row as fit. People can choose two to five instead, for all lists or per feature. Larger text can reduce the number so that names stay readable. Names in small cards end after two lines, and the open item shows them in full.

Keep width independent of density. Offer **Auto**, **Centred**, **Full width** and **Two columns** where the content supports them. Auto uses the whole useful area for collections and centres short forms. Split ordered lists in reading order with visible ranks or dates. Collapse when either column becomes unreadable, keep the preference and restore it when space returns. A detail view temporarily takes priority. Never duplicate a list or reserve a column for missing content.

Group related settings by task. On wide screens, align neighbouring headings and give the tile groups below them the same total height. Let the tallest content set the height for each band. Two tiles can fill the height of four in the next group. Start the next heading below both groups.

For three tiles, place one tall tile beside two stacked tiles. Preserve reading and keyboard order. Reflow when permissions, text size or available width change. A single tile spans the row. When groups stack on a phone, let each use its natural height. Fall back to a single column when the labels need more room. Apply these rules to Settings and Legal & Privacy.

Apply this to rankings, history, playlists and tracks, contacts and requests, shares, comparison results, league recommendations and standings, settings, legal topics and admin collections. Keep ranks and plays in order. On desktop, playlists can use wide single-column tiles. Keep the active filter in both views. Avoid separate page switches.

Keep single actions, login, forms, charts, playback controls and navigation in their own layout. A calendar stays a calendar. Change the results beneath it. See the [screen map](../reference/screens.md#mobile-and-desktop).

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

Across all 20 palette and background combinations, the lowest measured ratios on solid fills were 8.01:1 for primary text, 7.70:1 for muted text and 7.06:1 for text on the accent. The first two checks covered background, surface, raised and accent surface. Repeat after changing a role. Check the actual composited glass over dots, focus rings, badges and chart markers separately before making any accessibility claim.

Try the [walkthroughs](../how-to/test.md#feature-walkthroughs) at 320, 390, 600, 1024 and 1440 pixels and between those widths. Check the mobile keyboard, larger text, screen reader, reduced motion and focus order on the running app once available.

## Earlier Figma study

These steps describe the archived review flow only.

### Try the Figma prototype

Start at [Mobile Login · 402 × 874](https://www.figma.com/proto/6wZ4lNqx127uZ0ut9rmMZN/Analytify?page-id=74%3A3997&node-id=78-548&starting-point-node-id=78%3A548&scaling=scale-down) or [Desktop Login · 1320 × 944](https://www.figma.com/proto/6wZ4lNqx127uZ0ut9rmMZN/Analytify?page-id=74%3A3997&node-id=78-900&starting-point-node-id=78%3A900&scaling=scale-down). Both use German labels and sample data.

1. Click **Bearbeiten** to cycle through Spotify → Ocean → Iris → Ember → Evergreen → Spotify. The pencil only changes the accent for this review.
2. Choose **Mit Spotify verbinden** to jump to Stats. This simulates a successful return. The [planned login flow](../reference/screens.md#first-visit) includes setup, consent and recovery.
3. Switch between Songs, Artists and Genres. Choose a rank. The phone opens a sheet. The desktop updates the panel on the right. Try rank three to see a drop.
4. Open the gear and select **Kompakt**. Check the same ranking as a list, then switch back to **Normal**. Try another background independently of the accent. Close the panel with **×** or click outside it.

Search offers one example result. The period, date, comparison, refresh and notification controls show sample information. Other destinations and the legal link are placeholders. This preview has no Spotify connection, free-text search, saved settings or live data.

### Shared Figma components

Open the [Analytify file](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=74-3997).

- [00 · Foundations](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=76-191) contains the colour matrix, type styles, wordmark, icons and main components. Edit palette values in Background and their semantic aliases in Theme. Use Layout for spacing and radii. Keep instances free to inherit modes.
- [01 · Sketches](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=74-3996) contains 18 reference images. The current density rules below take precedence over older sketches.
- [02 · High Fidelity](https://www.figma.com/design/6wZ4lNqx127uZ0ut9rmMZN?node-id=74-3997) contains one Login and one Stats frame per device. Change the shared Login content, navigation, ranking, history chart or panel in Foundations. Use text, visibility and icon properties for differences in content. Reuse a single panel for messages. Add a new layout only when the structure changes.

Density selects tiles or rows. Ranking supplies the category and text for both layouts. Selection identifies the rank shown in the shared chart. Keep these independent. The sidebar, mobile bars and desktop bar share destinations. Use the sidebar as the full menu on narrow screens.

Course examples can help explain grouping, hierarchy and contrast. Revisit their visual choices when the content, devices or platform conventions change.

| What changes? | Where to change it |
| --- | --- |
| The accent across the app | Edit the shared colour variable for the affected mode. |
| Padding on every button | Edit the main button component. Keep instances linked. |
| One button’s label, icon or tone | Set its component properties. The tone uses the theme’s colour roles. |

Check the result in Stats and another screen that uses the same component. Verify that shared changes reach nested instances while their labels remain intact. Check for local overrides and pending library updates if a screen still shows the old design.
