# plethu patches to AccessKit

This fork's `main` is AccessKit release commit `6d0a5fe` (`accesskit` 0.25.2, `accesskit_consumer`
0.39.3, `accesskit_atspi_common` 0.21.2, `accesskit_unix` 0.24.2), plus one commit per theme so each
can be dropped or proposed upstream on its own.

[plethu/xilem](https://github.com/plethu/xilem) names every AccessKit crate it uses by this address and
`rev`, so its apps need no patch. An app that names one itself writes the same address and `rev`,
with all 40 digits, which keeps one copy of each type. An app whose toolkit takes AccessKit from
crates.io patches `accesskit`, `accesskit_consumer`, `accesskit_atspi_common` and `accesskit_unix`
together at one revision instead.

## Reachable filtering in accesskit_consumer

The filtered sibling iterator no longer keeps a stale descent flag after an empty transparent
container; previously, it could stop before later reachable siblings. Upstream evaluated each node's
exclusion rules once per ancestor, which made filtering deep trees quadratic.
`common_filter_reachable` and the memoizing `ReachableFilter` now evaluate them once per node. Drop
when the pinned release fixes both.

## Expanded state and filtered exposure in accesskit_atspi_common

A node's expanded state maps to AT-SPI EXPANDABLE and EXPANDED, as in Chromium and GTK. Upstream
reads it only on Windows and iOS, so Linux screen readers can't tell which disclosure is open.

The clipping filter depends on ancestor transforms, clips and neighbouring controls, but upstream's
change callbacks covered only the nodes an update touched. After scrolling, the adapter could
advertise controls whose D-Bus interfaces weren't registered. The adapter now reconciles the
affected region once per update, announces changed child lists after registration, and sends nodes
entering or leaving exposure through its own add and remove paths so AT-SPI cache events still fire.
Drop when upstream exposes expanded state and keeps filtered exposure consistent after scrolling.

## Cached exposure in accesskit_atspi_common

Requests that walk many nodes (child lists, parents, indices, cache items, hit tests, selection),
initial registration and each update filter through one `ReachableFilter` per tree state instead of
re-walking every node's ancestors. On deep trees the uncached walks held the tree lock long enough
to stall the toolkit's updates and screen-reader requests behind each other. Builds on the two
themes above; drop when upstream filters through a cache.

## Value text in accesskit_unix

Upstream [#891](https://github.com/AccessKit/accesskit/pull/891) (`f0a9cb9`), carried unchanged,
publishes a node's value text as the AT-SPI Value `Text` property, which Orca reads instead of the
number. Drop when the pinned release includes it.
