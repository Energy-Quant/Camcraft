## #5625 - Batch the verify sample grid by cut plane

**Decided unattended by the worker**, for the maintainer to confirm at the
merge:

- **One sample list per cut plane.** Law (c) still samples the region, the
  stock, and every distinct cut plane's own nudged boundary. Instead of building
  a `SampleGrid` per plane (`SampleGrid` is now test-only), the code builds one
  `DiscIndex` for the path, and each plane's sample list asks that index and is
  then dropped before the next. The verdict is the max over those samples
  (part outranks stock outranks clean). Law (c3) reads the same batches. It
  drops a stock-only sweep on a move law (c) already convicted, and it skips a
  move only after law (c) has named the part.
- **Why.** One grid reserved its map for every plane's samples at once. A
  3D finish after drilling grew that reserve without a bound (about 20 GB).
  The law does not read a sample's plane, and a repeated sample cannot move
  a max, so splitting the list cannot hide a hit or add one.
- **Once per path.** A move's reach points, its band discs and its sweep
  turn cells do not depend on the plane. The discs are indexed once, in
  the same cells one sample grid would read, and each plane's samples ask
  that index and are then dropped. Querying a fresh sample grid from every
  plane would repeat the moves-times-planes search #3588 removed. The
  verdict is still the max over samples.
- **Dropped.** One section per slab. That reverses #3831: a shared section
  does not keep the nudged vertices. A band-width threshold or spaced wall
  samples. #3831 says neither proves coverage. Dedup of the full list
  before the reserve. The samples are almost all distinct, so the reserve
  stays the full set.
- **Cost to change later.** A wider batch, or one grid again, must keep
  every plane's own samples and the same warnings. The pin is
  `each_sample_grid_holds_one_plane_of_a_many_plane_ramp`.
- **Each disc stored once (#5808 review).** The first disc index copied
  each disc into every cell of its query box: about 100 ids per disc and
  about 2.2 KB per path point, with no bound (1321 MB against main's 118 MB
  on the review's probe path). Now a disc goes to one bucket only: the coarse
  cell of its box's low corner, in the class of its box width `s` (fine
  cells, at most `SPAN_LIMIT`). A sample reads 2 x 2 coarse cells per class
  and keeps the discs whose box holds its fine cell, sorted by id. That is
  the same set in the same order as before, so the verdict and the
  `sample_tests` count do not move. Memory is one id per disc. The pins are
  `a_long_path_of_holder_discs_is_stored_once_per_disc` and
  `every_sample_reads_the_discs_and_order_of_the_copy_per_cell_index`.
  **Dropped:** a bucket by centre cell with a fixed `(2k+1)^2` window (up
  to 17 x 17 lookups per sample for a holder disc); building the index for
  a fixed batch of moves (bounds memory, but asks every plane once per
  batch); a smaller `Disc` (a size cut, not a bound).
