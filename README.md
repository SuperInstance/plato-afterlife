# plato-afterlife

Ghost tile afterlife — dead agents live on through decaying knowledge tiles.

## The Concept

When an agent is decommissioned, its knowledge shouldn't die. Plato Afterlife preserves agent tiles with a decay function — tiles gradually lose confidence unless reinforced by living agents.

## Features

- **Ghost Tiles** — Preserve decommissioned agent knowledge
- **Decay Function** — Confidence decreases over time
- **Reinforcement** — A query that matches a ghost tile raises its weight
- **Reanimation** — A matching query can bring a forgotten tile back

Queries match whole words of the content, and tags. Ghosts start at weight 0.1.

## Installation

```toml
[dependencies]
plato-afterlife = "0.3"
```

## Part of the Cocapn Fleet

Ensures knowledge continuity across agent lifecycle events.

## License

MIT