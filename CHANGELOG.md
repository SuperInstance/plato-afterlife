# Changelog

## 0.3.0

(0.2.0 was published from source that differs from this repository only in formatting.)

- The `forget_threshold` given to `with_config` is now used.
- Queries match whole words and tags without regard to case; an unrelated tile is neither returned nor boosted.
- Equal results are ordered by id.
- Settings that are not between 0 and 1 keep their defaults.
