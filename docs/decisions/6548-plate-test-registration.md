## #6548 - Register the plate test with the carried-stock tests

The plate regression runs in the existing `operations` suite as a submodule
of `carried_stock_depths`. It checks the stock left by a Face, so it belongs
with the tests for cutting levels after prior operations.

A direct registration would grow the oversized `operations.rs` file. A
separate test target would add a binary. Moving the registration later
requires changing the module declaration and any exact test-name filters.
