## #3529 - The GPU binning waits at most 10 s for the device

**Decided.** `binning_gpu::read_back` waits at most 10 s for its own
submission, then at most 100 ms for the map callback. A wait that ends is a
named `Err`, and the caller runs its CPU grid. The pattern and the two times
are those of the stock cut kernel (`cut_buf::read_back`, #2627).

**Why.** A device that does not answer blocked the calling thread with no
limit. Then the CPU fallback did not run.

**Dropped.** An off latch that stops later binning calls after one timeout,
as the stock cut has. `bin_facets` has no caller on a user path (#2621). Thus
there is no repeated wait to stop now. Without a latch, each later call on a
device that does not answer waits 10 s again before the CPU grid runs.

**Cost to change later.** Small: one `OnceLock` in `binning_gpu` that
`bin_facets` reads, as `cut_run` does.
