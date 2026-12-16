## #4324 - Path kernel: the order stage start, kept on `side/path-kernel` (addendum)

The main entry of #4324 was gathered into `RECOMMENDED.md` at the 0.31.0
cut. This addendum is the note that the side branch added after it.

**Sync into `side/path-kernel` (#5332, maintainer's decision of
2026-12-08).** The fix reached the side branch twice: as #4624 and, with
the sync of `main`, as the port above. The sync keeps the side version of
`starts()`: it returns `(bool, Curve)` pairs for the heavy-end second try
and gathers the tries with `partition`. `closed_from` is the same on both
sides and is kept once.
