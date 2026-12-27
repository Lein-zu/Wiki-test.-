# Loreforge chronology

The Timeline tab uses the selected workspace. Create calendars and categories, place events on fictional time axes, and share the inspection date with the Atlas. Edits first go to the local recovery journal. **Save chronology** writes the portable workspace file. **Commit chronology changes** commits it separately from wiki and atlas edits.

## Model

Each temporal axis has its own origin and unit. A position consists of an axis ID and a signed count of the axis's smallest indivisible ticks. Assign calendars to the same axis only when their rules define a common unit and the anchors establish a relationship. Different axes have no ordering or conversion relationship. An axis can exist without a calendar.

The Rust engine uses `i128`. JSON carries ticks as canonical signed decimal strings, including values beyond JavaScript's exact integer range. Positions support ±10³⁰ ticks and calendar labels support ±10¹² years, subject to both limits applying simultaneously. Time arithmetic uses integers. Screen placement rounds the visible relative position for CSS. This has no effect on saved time.

A `Calendar` defines a finite sequence of ordered rules. The first rule extends back indefinitely. Each later rule starts at its inclusive `anchor` tick and supersedes the previous rule at that moment. The anchor is the start of `anchor_day` in `anchor_year` under that rule. A reform can rename years, change day length, restart the week, or start partway through the old rule's civil day. Civil dates carry a rule ID so reused labels remain unambiguous. Dates outside that rule's validity produce an error.

| Calendar field | Semantics |
| --- | --- |
| `axis`, `id`, `name` | Temporal coordinate system, stable calendar ID, and display name. |
| `year_zero` | Internal arithmetic always has year zero. With year-zero labels disabled, internal years −1 and 0 display as −1 and 1. |
| `eras` | Optional alternative labels. `anchor_year` uses internal numbering. `first_label` is the label at the anchor. Labels increase in the `descending` direction through physical years. `years` bounds the era. An optional `year_zero` overrides the calendar's labeling convention for the era. Overlapping named eras are allowed. |
| `ticks_per_day`, `clock` | Physical day length in axis ticks and optional named radices. Each radix must divide the preceding unit exactly. A date retains tick-of-day even when a conversion falls between the named clock divisions. |
| `patterns` | Alternative year layouts. A layout lists uniquely named `month`, `days`, or `intercalary` segments with positive day counts. Use a single `days` segment for a calendar without months. |
| `cycle` | Repeating zero-based indices into `patterns`, aligned with internal year zero. Euclidean remainder selects a pattern before the epoch. Use a single pattern for uniform years. A longer cycle expresses irregular years, leap months, or any periodic rule. |
| `overrides` | Optional sorted records with a distinct internal `year` and zero-based `pattern`. These change specific years without extending the repeating cycle. |
| `weekdays`, `anchor_weekday` | Optional ordered weekday names and the zero-based weekday attached to the rule's anchor day, or to the next counted day if the anchor is intercalary. Segments with `advances_week: false` have no weekday. Use an empty list for a calendar without weeks. |
| Civil date | `rule`, optional `era`, display `year`, one-based ordinal `day`, and zero-based tick-of-day `time`. The Rust API also resolves a date from a named segment and day within it. |

Cyclic prefixes resolve an arbitrary year without walking intervening years. Sparse exceptions contribute cumulative offsets. Reverse conversion uses Euclidean division and a binary search, including before the epoch. Date arithmetic adds or subtracts signed axis ticks. Elapsed time and durations are exact axis tick counts. Completed calendar years count anniversaries within one rule, clamping an anniversary beyond a short year's length to its last day. When a calculation crosses a reform, elapsed ticks still work and completed years require an explicit anniversary convention.

Date input is strict. An impossible ordinal, a missing year zero, an out-of-range clock value or a date cut off by a reform is an error. To roll a date across a boundary, add ticks to a valid moment and convert back under the active rule. A named era can still label the final internal year when skipping zero puts the default label beyond the display limit. Age calculations use internal years and retain the birth time on the clamped anniversary.

This standalone calendar definition describes a five-year cycle with an intercalary day in years at cycle position four. Its signed labels skip zero, and its 60-tick day contains five watches of three bells each.

```json
{
  "id": "coastal",
  "name": "Coastal Calendar",
  "axis": "world",
  "year_zero": false,
  "rules": [{
    "id": "original",
    "anchor": "0",
    "anchor_year": 0,
    "anchor_day": 1,
    "ticks_per_day": 60,
    "clock": [{"name": "watch", "radix": 5}, {"name": "bell", "radix": 3}],
    "weekdays": ["Salt", "Wind", "Ash"],
    "patterns": [
      [{"name": "Tides", "kind": "month", "days": 90, "advances_week": true}],
      [{"name": "Tides", "kind": "month", "days": 90, "advances_week": true},
       {"name": "Lanterns", "kind": "intercalary", "days": 1, "advances_week": false}]
    ],
    "cycle": [0, 0, 0, 0, 1]
  }]
}
```

Enter `coastal/original/1/1/0` to refer to the anchor. Enter `coastal/original/-1/91/59` for one tick before it.

## Events and evidence

Use **New event** or **Edit selected event**. The common event fields accept `axis@tick` or `calendar/rule/[era/]year/day/tick-of-day`. Leave a bound blank for an unknown date. Enter two references separated by `..` for a range. Append `~` and a label for an approximation. For example, `world@-60 .. world@-40 ~ after the first snowfall` records a bounded approximation. The full event record exposes participants, locations, linked articles and atlas targets, parent events, sources, notes, and dependency or causal relations.

An instant has one evidence field. A span has separate start and end evidence. Each may be `unknown`, `exact`, `range`, or `approximate`. An exact date holds one date reference. A range or approximation carries explicit inclusive bounds, and an approximation also carries a label. A reference is either `{"kind":"moment","moment":{"axis":"world","tick":"-5"}}` or a `civil` reference containing `calendar` and a `date` object. The original civil reference remains in the file. Changing a rule can change what a civil date resolves to. Use an axis moment for a date that should stay fixed across rule revisions.

Events have a stable ID, title, axis, occurrence, optional category and color, and a configurable track name. The four canon statuses are `canonical`, `disputed`, `hypothetical`, and `non_canonical`. A parent expresses grouping and expected containment. `depends_on` and `caused_by` express relationships. Setting `requires_precedence` asserts the prerequisite or cause ends at or before the dependent event starts. Without that field, a relationship does not impose any chronological order.

Validation reports definite contradictions, uncertain comparisons, incomplete evidence, and documented fictional exceptions. An event or relationship's `exception` explains an intentional violation. Parent cycles are always contradictions. Missing event references remain visible for repair. Structurally invalid records, such as reversed uncertainty bounds or civil dates that cannot resolve, fail validation. Explicitly contradictory event timings can be saved and inspected. The charts only place consistent coordinate extents, and the Unplaced events view includes reversed spans and events with no usable dates.

Event endpoints are inclusive. Two exact spans meeting at a tick overlap there, and a prerequisite ending at that tick can satisfy precedence. A single instant always has zero elapsed duration, even if its placement is unknown. An uncertain instant cannot contain a span whose minimum duration is positive. The selected record shows its authored bounds, approximation label and sources. Only exact instants offer **Inspect event date**.

Canon is a classification and filter. Two accounts can share an axis and disagree. Represent them with distinct IDs and sources. Relationships on those records still participate in validation. Independent axes express unrelated histories and cannot be compared until a temporal relationship is defined. Version 1 has no branch inheritance or automatic reconciliation of accounts.

The chart uses the possible extent of an event and hatches uncertain spans. Unknown dates get no point estimate. A span with one known endpoint reaches the relevant viewport boundary. Use the track checkboxes to collapse groups. Search, canon and category filters apply to chart, list, and table. The chart queries an augmented interval index and mounts at most 80 event rows at a time, including when thousands intersect one instant. The list and table use the same ordering and pagination. The date calculator converts a reference to another calendar on its axis, adds signed ticks, computes elapsed time, and counts completed years when the rule allows it.

## Historical geography

Select a saved map, era, layer or feature and open its validity editor from the Atlas. A record identifies the existing target, an axis, an inclusive `from`, and an exclusive `until`. Either boundary can be null for indefinite validity. All date references must resolve on the same axis. Records for one target on one axis cannot overlap. Targets without chronology records for the selected axis retain their normal visibility.

Use adjacent records to change ownership or environmental conditions without copying geometry. To change a border's geometry, preserve the earlier feature, create its successor, and date both. Settlements and routes can appear or disappear using the same validity mechanism. Layers and existing era snapshots can receive validity as well. The base raster is shared. Historical inspection makes geometry read-only until you clear the date. Use an exact event's **Inspect event date**, the calculator result, or the shared date inputs to set that date. Both tabs display the same coordinate. Event references can open linked atlas targets, and historical atlas records can open associated events.

Chronology points to atlas IDs and the stable wiki identity already used by the atlas. The first article link can add its identity marker to Markdown. Commit that marker with **Commit article changes**. New or changed references added through the workspace service must resolve to saved atlas targets and unique articles. Before removing an event, remove incoming parent, dependency, causal and historical references. Map saves and deletions check both the saved chronology and this profile’s applied draft. Redirect or remove affected timeline links and save chronology first. A change to an existing target's geometry changes every historical view that uses it. Keep separate feature IDs for different shapes. Older undo entries, other profiles and out-of-band imports can still reintroduce dangling references. Review those links when opening the corresponding event or map. Map imports, tiles, layers, topology, and existing wiki article layouts retain their portable formats.

## Persistence and recovery

The reserved root file `chronology.loreforge.json` is UTF-8 JSON. Version 1 has `version: 1` and arrays named `calendars`, `categories`, `events`, and `geography`. Arrays may be omitted when empty. IDs within each collection are unique. Calendar, rule, era, axis, category and supplied event IDs use portable lowercase slugs. Desktop-created events and atlas validity records get UUID-based IDs. Atlas and article references preserve their existing identifiers.

The portable file is capped at 16 MiB, 50,000 events and 50,000 historical records. Individual calendars allow 128 rules. A rule allows 128 patterns, 128 named segments per pattern, 4,096 cycle entries and 4,096 exceptional year entries. A day can contain up to 10¹² ticks. The byte limit can take effect before count limits. If indentation would exceed the limit, the writer tries compact v1 JSON. An oversized edit fails before replacing the draft. Markdown remains authoritative for article text and the wiki's SQLite index remains disposable. Chronology builds its temporal indexes in memory. No calendar service or new dependency is required.

Treat the editor token as opaque. For an applied draft it covers the entire journal, including undo and redo. Writes recheck SHA-256 hashes of the portable file and journal, including whether either file appeared or disappeared. Even whitespace changes to a saved file invalidate clean local history. The portable file and the journal are each replaced atomically in separate operations. The journal lives outside the checkout and keeps the current draft plus up to 12 undo/redo edits within a 34 MiB cap. History may be trimmed for large documents. An interruption between file replacement and journal checkpoint is recovered by comparing the saved document with the journal. If the disk copy changed or became unreadable while a draft was outstanding, the Timeline lets you copy the draft’s complete JSON. Repair an invalid or unreadable disk copy before discarding the draft.

Git sync validates the prospective regular file, size, version, calendar rules and chronology schema before a fast-forward transfer. The same clean-checkout and divergence protections used for wiki and atlas changes apply. Save or discard applied chronology drafts before committing or syncing. A fast-forward that removes an existing chronology is refused in either direction. Review intentional deletions directly in Git. Git does not automatically merge chronologies. Review conflicts in Git, keeping stable IDs when merging records. A live edit form is held in memory until **Apply record**. Desktop mutation locks and optimistic checks cannot provide an atomic transaction with external editors or Git processes. File flushing and replacement do not guarantee directory-entry durability across every possible power loss.

Timeline navigation queries a per-axis interval index. Atlas inspection groups the selected map’s validity records by axis and target, then finds the most recent start at or before the selected tick and checks the exclusive end. Gaps hide that target. An expired layer or era also hides its descendants in the inspector. Overlapping validity for distinct targets remains legal. Search the record editor by ID, name or owner to locate history beyond the first 100 results.

The calendar engine and chronology validator build independently of Tauri, Git and SQLite. Future adapters can reuse date resolution, comparisons, duration bounds, age calculations, bounded range queries and historical atlas selection. Calendar definitions, detailed event metadata, categories and validity records currently use a structured JSON editor. The calculator uses one axis at a time, and automatic three-way merges, date-dependent base rasters, nested visual timeline trees and anniversary rules across reforms remain outside this implementation.
