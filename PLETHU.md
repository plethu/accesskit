# plethu patches to AccessKit

The `main` branch of this fork carries the AccessKit changes needed by plethu's native apps on top of release commit `6d0a5fe` (`accesskit` 0.25.2, `accesskit_consumer` 0.39.3, `accesskit_atspi_common` 0.21.2, `accesskit_unix` 0.24.2), the newest release in the family Xilem 0.5.0 depends on. Each theme below is one commit, so it can be dropped or proposed upstream on its own.

[Recite](https://github.com/plethu/recite)'s Writer relies on every theme, while [cuebook](https://github.com/plethu/cuebook)'s lab and [dapple](https://github.com/plethu/dapple)'s lab pin the same revision. Apps patch `accesskit`, `accesskit_consumer`, `accesskit_atspi_common` and `accesskit_unix` at one revision. `accesskit_unix` and `accesskit_atspi_common` depend on the others by path, and at this revision `accesskit` is the published 0.25.2 source, so patching all four keeps one copy of each type. Each crate keeps its source, licence and upstream notices, with the Chromium-derived notice for `accesskit_atspi_common` remaining in `LICENSE.chromium`. No lint suppression, baseline or exception is added.

## Reachable filtering in accesskit_consumer

In the filtered sibling iterator, an empty transparent container could leave behind a stale descent flag when moving into the next pruned subtree, causing iteration to stop before later reachable siblings, including a Portal's scroll bar. Both directions now assign that flag from the current filter result. The defect is still present in 0.39.3. Forward, reverse and mixed traversal are covered by the `filtered_siblings` tests.

Previously, the Unix adapter's ancestor-aware exposure wrapper called the recursive common filter again for every ancestor, a cost that camera updates amplified. A new `common_filter_reachable` entry point evaluates each ancestor's local exclusion rule once while keeping the existing focus, hidden, transparent/graft, nearest-included-parent and adjacent-sibling rules; the original filter and its other callers are unchanged. Differential tests compare it with the old wrapper across geometry, focus, hiding and child-order updates, and in a fixed 32-level case, base-rule evaluations drop from 1,157 to 68. A single visibility query then proves a target and its raw ancestry unhidden, and ancestor checks reuse that proof. Fixed unclipped chains at depths 16, 32 and 64 now visit 19, 35 and 67 hidden-state ancestors instead of 2,093, 13,653 and 97,957.

`ReachableFilter` memoizes inherited visibility, combined transforms, local results and ancestor exclusion for a single tree state, making region filtering cost one evaluation per node rather than one per node and ancestor. Because the clipping rule takes its parent filter, sibling filter and bounding boxes as inputs, direct and memoized callers share it. A cache serves one tree state and is never invalidated; in a fixed 64-deep region, each node needs at most one base check.

This theme can be dropped once the pinned consumer passes these tests along with Writer's `atspi_exposure` regressions, which check the adapter's child list, indices, focus changes and interface ledger.

## Expanded state and filtered exposure in accesskit_atspi_common

A node's expanded state maps to AT-SPI as in Chromium and GTK: a node that reports one is EXPANDABLE, and EXPANDED while open. Upstream reads this state only on Windows and iOS, leaving Linux screen readers unable to tell which of Writer's scene disclosures was open. Opening, closing, gaining and losing the state are tested in `adapter/expanded_tests.rs`.

Scrolling could break filtered exposure because the consumer's clipping filter depends on ancestor transforms, clip bounds and neighbouring controls while its change callbacks covered only directly updated nodes. As a result, the adapter could advertise controls whose D-Bus interfaces had not been registered. The adapter now reconciles the affected clipping region once per update and announces changed child lists after registration. Its shared filter checks pruned ancestors through transparent containers, matching the initial traversal, while same-bounds text edits stay on the direct-node path. Nodes entering and leaving exposure go through the adapter's own add and remove paths, so upstream's AT-SPI cache events still fire for them. The private adapter cost test covers 1,000 controls, and Writer's `atspi_exposure.rs` covers scroll reversal, resizing, boundary siblings, nested clips, hidden parents, focus and event ordering.

To keep reconciliation cheap, a parent whose child-list update is already queued is not filtered again; on a fixed camera update of 128 controls, that held filter calls to 3,112 instead of 4,150. Filtering each region through one consumer cache per tree state and running a full update only on the updated node reduces the same translation to at most two uncached filter calls and no emitted events. Native map panning had spent about half its client CPU here. Queued child edges are diffed through the same caches, cutting a translation across the clip from 270 uncached calls to 36.

Remove this theme once the pinned toolkit includes these corrections and Writer's state and exposure regressions and native probe pass: expanded state changes and complete traversal after scrolling.

## Value text in accesskit_unix

Upstream [#891](https://github.com/AccessKit/accesskit/pull/891) (`f0a9cb9`) is carried unchanged. It publishes a node's value text as the AT-SPI Value interface's `Text` property and announces a change to that text alone, which this fork previously carried as its own patch. It is not in a release yet. Drop it when the pinned family includes it. Xilem's slider and split set a string value only from text meant to be spoken, since Orca reads this text instead of the number.

## Dropped since the previous series

The previous series sat on `f40dfc01`. Its backports of the disabled-state fix and of [#715](https://github.com/AccessKit/accesskit/pull/715) and [#741](https://github.com/AccessKit/accesskit/pull/741) are in this release. Its commit resolving `accesskit` from crates.io is replaced by apps patching `accesskit` at the same revision.
