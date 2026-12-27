# Internal links

Loreforge links work offline using the same parser in the desktop index and
WebAssembly preview. The first level-one Markdown heading is the article title;
without a heading the filename slug is used.

- `[[Capital City]]` links by title, slug or alias (case-insensitive).
- `[[Capital City|the capital]]` uses custom display text.
- `[[slug:capital|the capital]]` chooses a particular filename or historical
  slug alias. Existing `[the capital](capital.md)` links also resolve by slug.
- `[[id:0123456789abcdef0123456789abcdef|the capital]]` uses the existing stable
  Loreforge article ID, shared with Atlas features and Timeline events.

Start typing `[[` in the Markdown editor and choose an autocomplete result.
Suggestions show title and slug, and use the stable identity when available.
Replacing a target inside a complete link keeps its display label. Code examples
and escaped openings do not trigger completion. Write alias and ID comments on
standalone lines outside code blocks. A fenced example cannot bind an article.
Blue links open articles; hovering shows the title and a short plain-text
excerpt. Red links are missing or ambiguous. A missing name opens a new,
unsaved article draft with a suggested slug; save it to resolve the reference.
Missing stable IDs must be restored or explicitly repaired. Ambiguous links
never choose an arbitrary article; use autocomplete to disambiguate. Back and
Forward navigate previously opened articles. Save or discard edits before
navigation. History is session-local and cleared on workspace refresh/switch
or pull, independently of Git revision history.

Backlinks are derived from saved Markdown and deduplicated by source article.
Unlinked mentions show existing names in the current draft's ordinary text,
excluding recognized wiki links and code. The detector uses case-insensitive
word boundaries and skips ambiguous names; this is a heuristic, not linguistic
entity recognition. Cycles are permitted, and following links never recursively
renders other articles.

## Renames, aliases, and deletion

The **Rename / move article** control changes the article's filename within
the flat `articles/` directory. It retains old names as portable HTML comments:

```markdown
# New City

<!-- loreforge-alias: Old City -->

<!-- loreforge-alias: old-city -->

<!-- loreforge-id: 0123456789abcdef0123456789abcdef -->
```

Save retains historical titles and aliases. The desktop editor also records
the current slug on save so external same-directory renames retain links.
For older files moved outside Loreforge, add an alias for the old filename
before moving it, or use the in-app rename. Preserve the identity marker
when moving/renaming externally, and use **Refresh disk** after external edits.
Nested article folders are not supported. Alias names can be added manually
with one marker per line; old aliases are retained by normal article saves.
Do not reuse a historical slug or alias for a different article unless you
intend to make those name-based links ambiguous. A copied article draft strips
identity and alias markers, preventing accidental identity reuse.

Moving checks the original body for concurrent edits, rejects occupied
destinations, writes the new file without overwrite, and then removes the
old file. If interrupted after writing the destination, both copies can remain;
resolve the duplicate in Markdown (or Git) and refresh rather than discard
either blindly. Atlas and Timeline retain their existing stable-ID references;
a duplicate ID is not resolved to either copy. Deleted articles produce red
links after refresh; existing Atlas/Timeline references report missing identity
instead of silently retargeting. Restore the original file via Git to recover
stable references. Article deletion itself remains an external filesystem/Git
operation.

## Storage and synchronization

Markdown stores names, aliases, article identities and links. The disposable
SQLite index maps normalized name, slug and ID keys to claiming articles and
incoming sources, including typed article properties inside lists. Conflicting
keys resolve to no owner. Backlinks exclude the current article and collapse
repeated links to one source. Saving or moving an article updates its rows in
a transaction. A complete refresh derives the same rows from the files.
Rebuild the index when files change externally. Use the existing article
commit, pull and push workflow; aliases and moves are ordinary Markdown
changes in Git. The legacy browser prototype is unchanged.


Use stable IDs for durable references. A bare title, alias or slug names
whoever currently owns that key. After an external deletion and reuse, no
portable evidence ties the name to its former owner. Restore the original
file and check history before reusing names. The app checks stable IDs on
disk when following links, including Atlas, Timeline and Wiki history.
Refresh after external changes to rebuild the name catalog and backlink counts.

The app checks prospective Git trees for both pull and push. Repair broken
metadata, duplicate IDs and missing transferred markers before retrying.
Review intentional deletion of bound articles, the last Markdown file or
the whole Atlas using system Git. These checks do not change Git history.
