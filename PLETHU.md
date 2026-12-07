# plethu patches to AccessKit

The `main` branch of this fork carries the AccessKit changes needed by plethu's native apps on top of revision `f40dfc01a0c0e76de535969f82fb35e19513737d`. They are split into four commits, one per theme below, letting each change be dropped or proposed upstream on its own. These commits patch `accesskit_consumer` 0.36.0, `accesskit_atspi_common` 0.18.1 and `accesskit_unix` 0.21.1, the versions used by the pinned Masonry graph (AccessKit 0.24.1).

[Recite](https://github.com/plethu/recite)'s Writer relies on every theme, while [cuebook](https://github.com/plethu/cuebook)'s lab and [dapple](https://github.com/plethu/dapple)'s lab pin the same revision. Because `accesskit_unix` depends on `accesskit_atspi_common` by path, all three crates must be patched at the same revision so it uses the patched copy. Each crate keeps its source, licence and upstream notices, with the Chromium-derived notice for `accesskit_atspi_common` remaining in `LICENSE.chromium`. No lint suppression, baseline or exception is added.

## Reachable filtering in accesskit_consumer

In the filtered sibling iterator, an empty transparent container could leave behind a stale descent flag when moving into the next pruned subtree, causing iteration to stop before later reachable siblings, including a Portal's scroll bar. Both directions now assign that flag from the current filter result. The defect is also present in the 0.38.0 source. Forward, reverse and mixed traversal are covered by the `filtered_siblings` tests.

Previously, the Unix adapter's ancestor-aware exposure wrapper called the recursive common filter again for every ancestor, a cost that camera updates amplified. A new `common_filter_reachable` entry point evaluates each ancestor's local exclusion rule once while keeping the existing focus, hidden, transparent/graft, nearest-included-parent and adjacent-sibling rules; the original filter and its other callers are unchanged. Differential tests compare it with the old wrapper across geometry, focus, hiding and child-order updates, and in a fixed 32-level case, base-rule evaluations drop from 1,157 to 68. A single visibility query then proves a target and its raw ancestry unhidden, and ancestor checks reuse that proof. Fixed unclipped chains at depths 16, 32 and 64 now visit 19, 35 and 67 hidden-state ancestors instead of 2,093, 13,653 and 97,957.

`ReachableFilter` memoizes inherited visibility, combined transforms, local results and ancestor exclusion for a single tree state, making region filtering cost one evaluation per node rather than one per node and ancestor. Because the clipping rule takes its parent filter, sibling filter and bounding boxes as inputs, direct and memoized callers share it. A cache serves one tree state and is never invalidated; in a fixed 64-deep region, each node needs at most one base check.

This theme can be dropped once the pinned consumer passes these tests along with Writer's `atspi_exposure` regressions, which check the adapter's child list, indices, focus changes and interface ledger.

## State and filtered exposure in accesskit_atspi_common

Disabled controls now report as disabled rather than enabled and sensitive. This backports [upstream's fix](https://github.com/AccessKit/accesskit/commit/6ee0558b6315b3ef1594db24ce45a030ecac7cb5), which shipped in `accesskit_atspi_common` 0.21.0 and requires a newer AccessKit family; it also removes a redundant `enum_variant_names` suppression in `events.rs`.

A node's expanded state maps to AT-SPI as in Chromium and GTK: a node that reports one is EXPANDABLE, and EXPANDED while open. Upstream reads this state only on Windows and iOS (checked in `platforms/atspi-common/src/node.rs` at upstream `9986e655`), leaving Linux screen readers unable to tell which of Writer's scene disclosures was open. Opening, closing, gaining and losing the state are tested in `adapter/expanded_tests.rs`.

Scrolling could break filtered exposure because the consumer's clipping filter depends on ancestor transforms, clip bounds and neighbouring controls while its change callbacks covered only directly updated nodes. As a result, the adapter could advertise controls whose D-Bus interfaces had not been registered. The adapter now reconciles the affected clipping region once per update and announces changed child lists after registration. Its shared filter checks pruned ancestors through transparent containers, matching the initial traversal, while same-bounds text edits stay on the direct-node path. The private adapter cost test covers 1,000 controls, and Writer's `atspi_exposure.rs` covers scroll reversal, resizing, boundary siblings, nested clips, hidden parents, focus and event ordering.

To keep reconciliation cheap, a parent whose child-list update is already queued is not filtered again; on a fixed camera update of 128 controls, that held filter calls to 3,112 instead of 4,150. Filtering each region through one consumer cache per tree state and running a full update only on the updated node reduces the same translation to at most two uncached filter calls and no emitted events. Native map panning had spent about half its client CPU here. Queued child edges are diffed through the same caches, cutting a translation across the clip from 270 uncached calls to 36.

Remove this theme once the pinned toolkit includes these corrections and Writer's state and exposure regressions and native probe pass: enabled and sensitive changes, rejection of disabled actions, and complete traversal after scrolling.

## Resolving accesskit from crates.io

The three patched crates take `accesskit` from crates.io to ensure their types match the ones used by Masonry and the apps. This exists only for plethu's apps and goes when the patches do.

## Value text and activation in accesskit_unix

A node's value text is now published as the AT-SPI Value interface's `Text` property (at-spi2-core 2.46), as GTK 4 does, or as an empty string when there is none. Upstream publishes only the number (checked in `adapters/unix/src/atspi/interfaces/value.rs` at upstream main, 7 December 2026), which meant a Linux screen reader spoke a slider as its number where Windows and macOS spoke its text: cuebook's lab position slider said "2" for "2 seconds of 8". Orca has read `Text` since Orca 46 and falls back to the number when it is empty; changing the text alone now announces the value. `adapter/value_tests.rs` tests this behaviour, and the property was checked with `busctl` on a running app. The commit also carries rustfmt's reformatting of `old_ids` and `new_ids` in `node.rs`, which should be omitted when proposing it upstream. Since a published string is read instead of the number, the xilem fork's slider and split set a string value only from text meant to be spoken.

Upstream [#715](https://github.com/AccessKit/accesskit/pull/715) (`e7299a7`) is cherry-picked unchanged; it ships in `accesskit_unix` 0.22.0, which requires a newer AccessKit family. at-spi2-core 2.61 removed `org.a11y.Status.ScreenReaderEnabled` (at-spi2-core `c674dc9`). Since 0.21.1 waited only for that property before activating, no adapter reached a screen reader on a current desktop. Activation now follows `IsEnabled`, which the launcher keeps true while an assistive technology listens.

Upstream [#741](https://github.com/AccessKit/accesskit/pull/741) (`a7d6545`) is backported by hand because its call sites in `bus.rs` differ around #719, which this line lacks. With activation working, a D-Bus error other than a broken pipe would otherwise panic the accessibility thread and leave the app silent to the screen reader for the rest of the session.

As upstream does, a second `IsEnabled` = true notification builds a new bus connection while active adapters keep their objects on the old one; their nodes then become unknown objects until the app restarts. Whether the launcher re-sends an unchanged `IsEnabled` was not checked.

Drop the backports when the pinned AccessKit family includes them, and drop the value text patch when upstream publishes it.
