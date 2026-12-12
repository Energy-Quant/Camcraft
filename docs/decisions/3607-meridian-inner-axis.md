## #3607 - The inner bound of a concave arc at the tool axis

**Cut, do not refuse.** Where a tangent of the inner bound goes below the axis,
the polyline is cut at the axis and has radius 0 between the two crossings.
The true arc has a radius of 0 or more, so this bound stays inside the tool and
stays within the sag limit. Dropped: a refusal by name for an arc that touches
the axis (the tool is correct, and the cut is exact plane geometry).

**A corner flat under `MIN_LEN` is no segment.** A bull nose whose corner
radius is under half its diameter by less than `MIN_LEN` starts its corner arc
at that height off the axis. The atoms keep the true corner. Dropped: a snap of
the corner radius to half the diameter (it changes the shape). A flat of
`MIN_LEN` or more, and a corner radius of half the diameter or more, make the
same points as before.

**A bad tool number is named by its field.** `FieldNotFinite`, `FieldNegative`
and `FieldZero` carry the name of the field. The old point-number refusals stay
for outline points. A zero diameter or flute length is included, because it had
the same wrong name. `OutOfRange` is not changed.
