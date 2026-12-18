# Tags and structured metadata

Open **Wiki**. The sidebar has expandable **Tags & filters**, **Manage tags**
and **Bulk edit** sections. Open an article and expand **Article metadata** to
assign tags, edit typed properties, set an optional canon status or apply a
template. Save the Markdown draft normally; template and tag-definition changes
are saved immediately and independently of article drafts.

## Tags

Create a tag with a slash-delimited path, e.g. `geography/countries`. Multiple
tags can be assigned to any article. Type all or part of the path into **Assign
tag** and choose a suggestion; click a tag chip to remove its assignment.
Use **Manage tags** to choose a color, rename the path (including descendants),
merge an exact tag into another, or remove an exact tag. Merge and removal do
not automatically affect descendants. Parent paths in the index may be implicit
and include all descendant assignments. Counts are unique articles, not tag
occurrences. Matching paths is case-sensitive in the hierarchy; duplicate active
names differing only by case are rejected. Selecting several paths uses AND
semantics and intersects the existing full-text article search.

Check article rows or explicitly select all matching articles, then choose a
tag and use the bulk assign/remove operation. Selection includes articles hidden
by later filters; its count is always shown in the Bulk edit summary. Clear it
when changing tasks. The backend preflights the selected files and applies
ordinary conflict-checked atomic per-file saves. A filesystem failure or race
can still leave a partially completed multi-file operation; the result reports
the completed count, and the operation is idempotent when retried.

Tags have immutable, initially human-readable IDs in the registry. A rename
changes paths without rewriting article assignments. A merge records a redirect;
removal records a tombstone so old references cannot silently attach to a newly
created tag with the same spelling. New IDs with a reused name get a suffix.
Unknown IDs authored manually are retained and shown using their literal names.
Removed assignments remain in the source Markdown as inactive references until
explicitly cleaned from an article. Neither merges nor removes destroy prose.

## Properties

Each article may have any set of named properties. Choose the type and set its
value in the article editor. Text, article and calendar reference values are
entered as ordinary text; other types accept JSON, with examples in the editor.
Properties are not required and can be removed independently. Updating a
property retains unfamiliar envelope fields; for a quantity, additional members
of its value object are also preserved. Explicitly remove a property before
changing its type.

Supported types:

| Type | Example value |
| --- | --- |
| text | `"Northern kingdom"` |
| number | `430000000` |
| boolean | `true` |
| quantity | `{"amount":11224189,"unit":"km²"}` |
| article | `"slug:vafige"` or a stable `id:…` reference |
| calendar | `"world-calendar"` |
| date | `{"kind":"civil","calendar":"world-calendar","date":{"rule":"old","year":3211,"day":1,"time":0}}` |
| date (absolute) | `{"kind":"moment","moment":{"axis":"world","tick":"-3000000000000000"}}` |
| atlas | `{"kind":"feature","map":"0123456789abcdef0123456789abcdef","era":"present","feature":"id-1"}` |
| list | `[{"type":"text","value":"Example"},{"type":"article","value":"slug:uon"}]` |

Article references use the shared link resolver, are navigable, and appear in
backlinks (including inside typed lists). Browse saved calendar IDs in the
editor; civil dates use the existing calendar/rule/era and one-based ordinal-day
model from [CHRONOLOGY.md](CHRONOLOGY.md). Atlas properties use the same map, era
and feature IDs used by Timeline. Browse maps and load feature choices, or enter
the reference directly; **Open feature** navigates the existing Atlas.
A reference to a missing or changed target is retained rather than silently
retargeted. Unresolved article/calendar/date values are flagged in the editor;
missing Atlas features are reported when opening them. Unsaved Atlas references
can be entered, but may fail to resolve if the corresponding draft is discarded.

Property filters intersect the text/tag filters. Select a property, comparison
(expected value in the same input notation used by that type) and optional
case-insensitive text substring. Sort ascending or descending by a property.
Numbers compare numerically (integer comparisons preserve the full JSON integer
range); quantities are comparable only when their unit strings match. Dates
compare by exact chronology tick on the same temporal axis, using the saved
calendar definitions. Sorting groups incomparable types, quantity units and
temporal axes deterministically, with missing properties last. No automatic
unit conversions or inferred relationships between fictional calendars.
Unknown and list values sort by their deterministic JSON representation.
A canon status is an optional free-form label, not an enforced workflow.

Built-in Character, Country, Settlement, Organization and Religion templates
are editable starter property sets. Defaults (including zero-valued numbers)
are placeholders, not asserted facts. Applying a template fills only absent
properties. Save or replace a reusable template from the current article's
properties, including unsaved values; this acts on the registry, not the
article. Existing articles are never modified when a template changes.
Deleting a template does not remove applied properties.

## Portable files and compatibility

The optional leading Markdown metadata block is a versioned JSON object enclosed
in a namespaced HTML comment:

```markdown
<!-- loreforge-metadata
{
  "version": 1,
  "tags": ["geography/countries"],
  "properties": {
    "Population": {"type": "number", "value": 430000000},
    "Area": {"type": "quantity", "value": {"amount": 11224189, "unit": "km²"}}
  },
  "canon": "tentative"
}
-->
# Vafige

Ordinary Markdown prose.
```

Only a leading block is interpreted; samples embedded elsewhere in articles do
not become metadata. The preview, normal FTS text search and mention detection
ignore this block. Raw Markdown still exposes it for editing and transport.
Legacy articles without a block retain their original contents until metadata is
added. A prose-only replacement retains the previous well-delimited block.
Structured edits preserve unknown fields and opaque future property types;
raw JSON edits and explicitly replacing/removing a property remain deliberate
user operations. Metadata and registry files use sorted map keys and stable
tag sets. Serialization escapes HTML comment delimiters inside value strings.
Unsupported versions and malformed blocks are preserved and flagged; repair
them explicitly in the raw Markdown or with an external editor. No speculative
migration or silent downgrade is attempted. Files with a structurally malformed
header must be repaired before saving that article.

`metadata.loreforge.json` in the workspace root contains the version, immutable
tag IDs/definitions, redirects, tombstones and named templates. It is created
only when registry changes are made. Unknown registry fields survive registry
operations. A registry is limited to 4 MiB, and each article metadata block
is limited to 4 MiB; property lists allow up to 32 nesting levels. Draft changes
use existing optimistic Markdown saves; registry changes compare the exact
original file before atomic replacement. The article commit operation includes
the registry, not unrelated root files. A tracked registry deletion, ignored
registry, malformed registry or unsafe incoming registry tree is rejected.
Commit via Wiki, then pull/push as usual. External edits require Refresh disk.

SQLite caches article metadata and outgoing references in memory; it is never
authoritative. Rebuilding from the Markdown files plus registry restores
filters, tags, and backlinks. Integer values cross the WebView IPC boundary
as serialized JSON text to avoid JavaScript's number precision limits.

## Scope

The property editor uses JSON input for compound values rather than a
spreadsheet-like editor. Property templates supply defaults; they do not enforce
schemas on every article. Bulk operations are not a cross-file transaction.
There is no automatic migration from unrelated YAML/TOML frontmatter schemas,
which remain ordinary Markdown; no existing data is rewritten to adopt this
format. Incoming or externally authored unsupported article metadata remains
readable as prose with an error in the metadata panel.


## Integrity checks

A duplicate JSON key at any depth or an integer literal outside the signed
64-bit to unsigned 64-bit range prevents structured rewriting. Quoted text
can hold larger exact integers. Fractions and exponent notation use binary64.
A leading UTF-8 byte order mark survives structured edits. Repair a malformed
header in the original file before replacing its prose. Keep a backup when
repairing metadata from newer clients. A malformed header can block a
destructive Atlas or calendar change whose safety cannot be checked.

When removing a saved map target or changing an existing calendar, Loreforge
checks saved article properties and reusable templates, including nested
lists. Remove or redirect affected references first. The check prevents
invalidating a previously resolvable civil date. A calendar reform that
changes the tick of a still-valid civil date retains the civil label. Review
the resulting placement before adopting a reform. The date picker starts
at the calendar's actual anchor using the displayed year convention.

Timeline event links use the event's article IDs. There is no standalone
event property type in schema v1. Future property types remain opaque.
