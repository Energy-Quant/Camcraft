## #7515 - the verify's island-section index: a Y-bucket grid over the region's own edges

- **Decided.** `SliceIndex` (#3615) lists `(loop, point)` pairs of the region's own edges in Y buckets, about 8 edges
  to a bucket, instead of a Y-slab index that copied every edge, both Y bounds and `usize` slab lists. A query applies
  the source's half-open test and `x_at` to each listed edge. Every plane is still sliced and kept (PR #3620's rule).
- **Why.** The island cache kept one section and index for each distinct cut plane until the path's verify ended. On a
  textured relief the index was 89 percent of the cache (133 bytes for each edge), and the peak of a 3D Finish grew
  with about the fourth power of the width (16.6 GB at 90 x 90 mm). The bucket grid keeps about 13 bytes for each
  edge; the region's points (16 bytes for each edge) stay.
- **Same verdicts.** The bucket of a Y never decreases as Y grows (correctly rounded subtraction and product, then
  floor and clamp), so an edge is listed in the bucket of every Y of its span, once. Listed edges that do not span the
  query fail the source's test. The XOR runs over the source's crossing set. Pinned bit for bit against
  `Region::contains` in `slice_index_tests.rs`.
- **Bucket count.** `edges / 8` against `edges / 2`: see the PR's table. The count moves only memory and time.
- **A section too large to number** (more than `u32::MAX` slots, loops or points) gets no index. The cache reads that
  as a failed slice, which fails closed, as a slice that does not section.
- **Dropped.** A bounded cache with recompute: a replay of the 60 mm access log needs 5.5 times (optimal eviction) to
  11.6 times (LRU) as many slices, and slicing is already most of the verify time. Merged or skipped planes: they
  change the sections that the laws judge (#3615). Releasing a plane after law (c) reads it: law (d) reads 77 percent
  of the planes again later.
- **Not done here.** The peak still grows with planes x section size. A bound needs a cheaper slice first (#3593),
  then a bounded cache.
- **Cost to change later.** Low: one file and its tests; `IndexedSlice`'s API is unchanged except that `new` returns
  `Option`.
