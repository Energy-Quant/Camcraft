## #5979 - 2D Contour stock to leave: upper bound of 1000 mm

**Decided.** `OpParams::is_sane` and `named_refusal` refuse a 2D Contour
`stock_to_leave` above `MAX_STOCK_TO_LEAVE_MM` (1000 mm) at command
creation, by name: `stock_to_leave must be at most 1000 mm (got ...)`.
The same bound refuses `stock_to_leave` plus a finish allowance, and
`ContourParams::validate` refuses a stock to leave past it before generation.

**Why.** 1e9 mm on a 0.25 mm region made generation allocate more than 2 GB
and not return (Prime Directive: validate early). No machine travels a metre
past the part, so 1000 mm is far above any real allowance and far below a
value that can hurt. The bound is a named constant in
`crates/motion/src/machining2d/contour_params.rs`, so `sane.rs` does not grow.

**Considered, dropped.** A bound from the machine travel or the stock size:
the command door has no world, and the stock may be unset. No other operation
bounds `stock_to_leave` above yet; this follows the existing "refuse by name"
pattern of `named_refusal` for Contour only (the issue's scope).

**Cost to change.** One constant. Other operations can reuse
`stock_to_leave_refusal` if they show the same fault.
