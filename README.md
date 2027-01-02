# plato-afterlife

Keeps what a retired agent learned, and lets it fade unless someone uses it. Each
lesson is a note with a weight. The weight drops every period the note goes unused,
and rises when a search finds it. Notes that fade far enough are forgotten.

It lives in memory and has no dependencies. In this crate a note is called a ghost
tile, and the record of the retired agent a tombstone.

## Quick start

```toml
[dependencies]
plato-afterlife = "0.3"
```

```rust
use plato_afterlife::{Afterlife, Tombstone};

let mut afterlife = Afterlife::new();

// Agent 7 is retired. Keep two things it learned.
let scout = Tombstone::new(7, "scout", "navigator").with_cause("replaced");
let ids = afterlife.harvest(
    &scout,
    &[
        "the north channel is shallow at low tide".to_string(),
        "radio drops out behind the island".to_string(),
    ],
);

// Later, another agent asks. 0.5 means at least half the words must match.
let found = afterlife.query("shallow channel", 0.5);
assert_eq!(found.len(), 1);
assert_eq!(found[0].tile.content, "the north channel is shallow at low tide");
assert_eq!(found[0].tile.source_name, "scout");

// Seven periods pass. The note that was used is still there; the other has faded.
for _ in 0..7 {
    afterlife.tick();
}
assert!(!afterlife.get(ids[0]).unwrap().forgotten);
assert!(afterlife.get(ids[1]).unwrap().forgotten);

// A forgotten note can still be found, and finding it brings it back.
assert_eq!(afterlife.query("radio", 0.5).len(), 1);
assert!(!afterlife.get(ids[1]).unwrap().forgotten);
```

`cargo run --example fading_notes` prints the weights period by period.

## How it works

- **You decide what a period is.** Nothing reads the clock; call `tick()` once a day,
  once a run, or whenever suits you.
- **A new note weighs 0.1.** Each `tick` takes 10% off notes not used since the last one.
  Below 0.05 a note is forgotten. `with_config` changes all three numbers.
- **A search matches whole words**, ignoring case. The relevance is the share of the
  query's words found in the note, plus 0.2 for each matching tag, at most 1. There is
  no stemming: "channels" does not match "channel".
- **`harvest` adds two tags**, `from:<name>` and `role:<role>`, so a search for
  `navigator` finds all that navigators left.
- **Every match gains weight**: a tenth of its relevance, and at least 0.06.
- **A forgotten note is harder to find**: its relevance counts half against your minimum.
  `prune_forgotten()` deletes forgotten notes for good.

## API

| Call | Result |
|---|---|
| `Afterlife::new()`, `Afterlife::with_config(start, decay, forget)` | an empty store |
| `.harvest(&tombstone, &[String])` | keeps the record and one note per lesson; returns their ids |
| `.add_ghost(content, agent_id, agent_name)` | keeps one note, without tags |
| `.query(text, min_relevance)` | `Vec<GhostMatch>` with `tile` and `relevance`, best first. `tile` is a copy from before the gain in weight |
| `.tick()` | `(u32, u32)`: notes looked at, and newly forgotten |
| `.get(id)`, `.tombstone(agent_id)` | one note; one record |
| `.prune_forgotten()` | how many were deleted |
| `.most_accessed(n)`, `.average_weight()`, `.active_ghost_count()`, `.total_resurrections()` | figures |

## Where it fits

- [plato-temporal-validity](https://github.com/SuperInstance/plato-temporal-validity) gives one record a shelf life. Use it when age alone decides, whether or not the record is used.
- [plato-tile-store](https://github.com/SuperInstance/plato-tile-store) keeps records with their history and saves them to disk.
- [plato-tile-scorer](https://github.com/SuperInstance/plato-tile-scorer) ranks records by several signals; its `ghost_score` is a place for a weight from here.

See [CHANGELOG.md](CHANGELOG.md) for changes.

## License

MIT
