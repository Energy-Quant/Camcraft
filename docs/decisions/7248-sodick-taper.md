## #7248 - Sodick AQ600L: 15 degree maximum taper, wire sizes in the description only

**Decided.** `assets/machines/sodick-aq600l.mch` states `edm.max_taper_deg`
15.0 (was 20.0). The source is the Sodick training manual for the LN1W /
LN2W control (AQ400L, AQ600L, AD360L), P/N 6300015, January 2012: a taper
with the standard guides must not pass 15 degrees (printed page 65), and a
steeper taper needs flush nozzles of a larger inside diameter (printed
page 74). The description cites the manual and tells the owner to raise
the value only for those guides and nozzles. `awt` leaves
`edm.example_values`: the manual's cover says that each of these models
comes with automatic wire threading (FJ AWT). The wire sizes of the manual
(.004, .006, .008, .010 and .012 in; .004 in only with the optional HTP
circuit, printed pages 2 and 26) are written in the description, not in
`edm.wire_diameters`.

**Why.** The shipped value must be the maker's value for the standard
machine; a 18 degree taper passed the create door on a machine that the
maker limits to 15. `edm.wire_diameters` is a strict list: each wire tool
and each condition row must match one entry within 0.001 mm. The manual is
the US edition, in inches, and a metric machine of the same model runs
0.25 mm wire (and the file's own example conditions use 0.25 mm). The
inch list (0.254 mm) would refuse that wire, a refusal that the manual
does not support.

**Dropped.** Keeping 20 degrees with a note on the guides: the
brochure page that gave 20 was not available, and no Sodick source in hand
names the guides for 20. Stating `edm.wire_diameters` with the inch sizes
and moving the example conditions to 0.254 mm: it refuses metric wire and
moves every LN2W golden for no safety gain. No sibling AQ400L file ships,
so no other file changes.

**Cost to change.** One number and one list in the `.mch` file, and the
pins in `crates/app/tests/wire_post/sodick_aq600l.rs` and
`crates/app/tests/wire_post/example_values.rs`.
