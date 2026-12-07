# Recite Writer patches

This branch carries fixes that [Recite](https://github.com/plethu/recite)'s Writer needs in
`accesskit_consumer` 0.36.0 and `accesskit_atspi_common` 0.18.1, and one that
[cuebook](https://github.com/plethu/cuebook)'s lab needs in those and `accesskit_unix` 0.21.1, on
top of revision
`f40dfc01a0c0e76de535969f82fb35e19513737d`. Each fix is its own commit, so it can be proposed
upstream separately; apart from the disabled-state backport and the two `accesskit_unix`
activation backports below, none is upstream yet. The
`build: Resolve accesskit from crates.io` commits and this file exist only for Recite and cuebook.

## accesskit_consumer

Source: `accesskit_consumer` 0.36.0 from crates.io, upstream revision
`f40dfc01a0c0e76de535969f82fb35e19513737d`, under MIT OR Apache-2.0. Upstream source and license
notices are retained.

The filtered sibling iterator carries a stale descent flag from an empty transparent container into
the next pruned subtree. It can then stop before later reachable siblings, including a Portal's
scrollbar. Both directions now assign that flag from the current filter result. This is a local
correction. The defect is also present in the locally inspected 0.38.0 source.

The exact source delta is in
the `accesskit-filtered-siblings` commit. The
`filtered_siblings` tests cover forward, reverse and mixed traversal. Writer's `atspi_exposure`
regression covers the adapter's child list, indices, focus changes and interface ledger. The owned
native `preview-trace` probes exercise scrolling after manuscript typing.

Drop this branch when the pinned toolkit's consumer dependency passes these regressions. No lint
suppression or baseline is added.

The Unix adapter's ancestor-aware exposure wrapper previously called the recursive common filter
again for every ancestor. Camera updates amplified that repeated traversal. The additional
`common_filter_reachable` entry point evaluates each ancestor's local exclusion rule once, retaining
the existing focus, hidden, transparent/graft, nearest included parent and adjacent-sibling rules.
It adds no exposure cache. The original common filter and other callers remain unchanged.

Apply the `accesskit-reachable-filter` commit
after the sibling commit. Differential tests compare the old wrapper with this entry point through
geometry, focus, hiding and child-order updates. The fixed 32-level case reduces base-rule
evaluations from 1,157 to 68. The complete consumer suite and Writer's exact interface-ledger
regressions must pass when replacing this local optimization.

Hardware profiling then found repeated inherited-hidden walks inside those base checks. A single
visibility query proves the target and its raw ancestry unhidden; ancestor checks and their
filtered-parent searches reuse that proof. Sibling branches retain inherited checks, and hidden
ancestry retains the original focused-node exceptions. There is no retained cache. Fixed unclipped
chains at depths 16/32/64 now visit 19/35/67 hidden-state ancestors, versus 2,093/13,653/97,957 in
the original wrapper. Test-only accounting records actual inherited visits. Differential cases
include hidden focused parents, active descendants, attached grafts and hidden adjacent branches;
`just writer check` runs the pinned consumer suite alongside the adapter regressions.

the `accesskit-reachable-cache` commit, applied
after the reachable-filter commit, adds `ReachableFilter`. It memoizes inherited visibility, combined
transforms, local results and ancestor exclusion for one tree state, so filtering a region costs one
evaluation per node instead of one per node and ancestor. The clipping rule now takes its parent
filter, sibling filter and bounding boxes as inputs, so direct and memoized callers share it. The
differential corpus compares both query orders with `common_filter_reachable` and with the original
wrapper, including bounding boxes. A fixed 64-deep region requires at most one base check per node.
A cache serves one tree state and is never invalidated.

## accesskit_atspi_common

Source: `accesskit_atspi_common` 0.18.1 from crates.io, upstream revision
`f40dfc01a0c0e76de535969f82fb35e19513737d`, under MIT OR Apache-2.0. The Chromium-derived notice is
retained separately in `LICENSE.chromium`.

The pinned Masonry graph uses AccessKit 0.24.1. Its Unix adapter incorrectly reports disabled
buttons as enabled and sensitive. This copy backports the owning adapter's
[upstream fix](https://github.com/AccessKit/accesskit/commit/6ee0558b6315b3ef1594db24ce45a030ecac7cb5).
The fix is published in `accesskit_atspi_common` 0.21.0, which requires a newer AccessKit family.

The disabled-state commit also removes the redundant `enum_variant_names` suppression in `events.rs`.
No lint baseline or exception is added. Its reproducible source delta is in
the `accesskit-disabled-state` commit.

the `accesskit-filter-exposure` commit fixes
filtered exposure after scrolling. The consumer's clipping filter depends on ancestor transforms,
clip bounds and neighbouring controls, but its change callbacks cover directly updated nodes. The
adapter could therefore advertise controls without registering their D-Bus interfaces. Reconcile the
affected clipping region once per update and announce changed child lists after registration. The
shared filter also checks pruned ancestors through transparent containers, matching initial root
traversal: removing a clipped branch cannot unregister descendants that were never exposed.
Same-bounds text edits retain the direct-node path. The private adapter cost test covers 1,000
controls; `recite-writer-xilem/tests/atspi_exposure.rs` covers scroll reversal, resizing, boundary
siblings, nested clips, hidden parents, focus and event ordering, with exact interface masks across
pruned-branch retirement. The native preferences drill checks real Wayland and D-Bus scrolling. This
is a local correction, not an upstream backport.

Drop this branch when the pinned toolkit incorporates both corrections. Run the state and
exposure regressions and the native probe: enabled/sensitive changes, rejection of disabled actions
and complete traversal after scrolling must pass. A successful dispatch alone proves no activation.

The sibling consumer override fixes a separate filtered-iterator defect which can omit a reachable
scrollbar from this adapter's child list. See
the consumer section above for its bounded source
delta and regression coverage.

the `accesskit-exposure-cost` commit, applied
after the exposure commit, avoids re-filtering a parent whose child-list update is already queued and
uses the sibling consumer's ancestor-aware filter. The parent is marked only after the existing
inclusion checks succeed. A fixed camera-update regression retains all 128 registered controls and
child edges while bounding filter calls at 3,200 (3,112 measured, previously 4,150). These operation
counts establish the local traversal improvement, not native frame latency or GPU performance.

the `accesskit-exposure-region` commit, applied
after the exposure-cost commit, filters each reconciled region through one sibling-consumer cache per
tree state. Only the updated node receives a full update. Other region nodes keep their data, so
they are registered or retired only when their exposure changes, and only then are their filtered
parents' child edges diffed. Unchanged nodes therefore receive no notifications, as upstream. Native
Map panning had spent about half its client CPU here. A fixed camera translation of 128 controls now
updates one node with at most two uncached filter calls, previously 3,112, and emits no events. A
translation across the clip registers and retires exactly the direct filter's changed exposure.

the `accesskit-cached-child-edges` commit,
applied after the region commit, diffs queued child edges through the same per-state caches.
Scrolling a manuscript queues many parents whose children cross the clip; their uncached child
filtering had become most of the remaining adapter cost. The fixed translation across the clip now
makes 36 uncached filter calls, previously 270, all from registering and retiring changed controls.

the `accesskit-expanded-state` commit maps a node's expanded state to AT-SPI, as Chromium and GTK
do: a node that reports one is EXPANDABLE, and EXPANDED while open. Upstream reads the state only on
Windows and iOS (checked in `platforms/atspi-common/src/node.rs` at upstream `9986e655`), so on
Linux a screen reader couldn't tell which of Writer's scene disclosures was open. State-change
events follow from the existing state diff. `adapter/expanded_tests.rs` covers opening, closing,
gaining and losing the state; Writer's native probes check the open scene's row through it. Drop
this commit when upstream maps the state.

## accesskit_unix

Source: `accesskit_unix` 0.21.1 from crates.io, upstream revision
`f40dfc01a0c0e76de535969f82fb35e19513737d`, under MIT OR Apache-2.0. The base this branch's commits apply to is
identical to the published crate's source. Patch it with the other two, at the same revision, so its path
dependency on `accesskit_atspi_common` is the patched one.

the `accesskit-value-text` commit publishes a node's value text as the AT-SPI Value interface's
`Text` property (at-spi2-core 2.46), as GTK 4 does, with an empty string when there is none.
Upstream publishes only the numeric value (checked in `adapters/unix/src/atspi/interfaces/value.rs`
at upstream main, 7 December 2026), so on Linux a screen reader spoke a slider as its number
where Windows and macOS spoke its text: cuebook's lab position slider said "2" for "2 seconds of
8". Orca reads `Text` for a value since Orca 46 (`AXValue.get_current_value_text` in
`src/orca/ax_value.py`), and falls back to the number when it is empty. A change of the text alone
now announces the value, as a change of the number does. `adapter/value_tests.rs` covers both at
`PlatformNode::value_text`; the D-Bus property's name was checked by reading it with `busctl` from a
running app. The commit also carries rustfmt's reformatting of the `old_ids`/`new_ids` lines in
`node.rs` from the exposure commits; leave that out when proposing it upstream. Masonry's slider and
split set a string value only from text meant to be spoken (the xilem fork), since a published string
is read in place of the number. Drop this commit when upstream publishes the text.

The `fix: Watch the IsEnabled property` commit is upstream's
[#715](https://github.com/AccessKit/accesskit/pull/715) (`e7299a7`), cherry-picked unchanged: it
ships in `accesskit_unix` 0.22.0, which needs a newer AccessKit family than Recite's. at-spi2-core
2.61 removed `org.a11y.Status.ScreenReaderEnabled` (at-spi2-core `c674dc9`), the only property
0.21.1 waits for before it activates, so on a current desktop no adapter on this branch reached a
screen reader. The launcher now keeps `IsEnabled` true while an assistive technology listens, and
Orca sets it as it starts. Drop the cherry-pick when the pinned AccessKit family includes it.

The `fix: Don't panic on recoverable D-Bus errors` commit is upstream's
[#741](https://github.com/AccessKit/accesskit/pull/741) (`a7d6545`), backported by hand: its call
sites in `bus.rs` differ around #719, which this branch lacks. Before activation worked, a D-Bus error
other than a broken pipe could never happen; now it would panic the accessibility thread, leaving
the app silent to the screen reader for the rest of the session. Drop it with the cherry-pick above.

As upstream does, a second `IsEnabled` = true notification builds a new bus connection while active
adapters keep their objects on the old one, so their nodes become unknown objects. Whether the
launcher re-sends an unchanged `IsEnabled` wasn't checked; upstream main behaves the same.

