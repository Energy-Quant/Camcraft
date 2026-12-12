## #6050 - Red main: the span callers of #6010 and the stamp test temp file

**What was decided.** The three span callers that #6010 added with the old
one-argument `Extent::add_path` give the tool name and length that #5921
made the law. `posting_pattern` reads the installed tool
(`tool_body::judged`, flute + shank + holder), as `machine::check_ops`
does, so the copies and the program judge one length for one tool. The
simulation viewer check (`camcraft-sim check`) reads the stack of the T map
(flute + shank + holder), the stack that its fixture law reads. A tool that
is lost, whose body is refused, or whose T map entry states no flute or no
holder gives NaN: the span check then refuses the Z span by the tool's name.
The two #5640 stamp tests save to one temp file for each saved version.

**Why.** The Z slide reaches the gauge line (#5903); a caller without the
length would judge the tip span again. The temp file was shared by two
tests that run in parallel in one process, so one test removed the file of
the other (reproduced 5 of 6 runs).

**Dropped.** A guessed length (for example the flute alone) for an
unstated T map entry: a short guess passes a set-up that the slide cannot
reach. A serial lock on the two stamp tests: one file each is the cause fix.

**Cost to change later.** One helper at each of the two callers.

Review record: the first review slot of the head 8be5157ae stayed open without a review for more than two hours. The head was moved with this note only, so that a new review slot could be taken. No code changed.
