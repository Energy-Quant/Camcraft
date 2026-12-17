## #4895 - The later-kinds list has 36 kinds outside phase 1, not 33 (Q11)

**Decided.** Section 1.4 of the design lists the 36 kinds outside phase 1
that the seed table `KindInfo::ALL` has today, and the 12 phase-1 kinds
outside milestone 1.

**Why.**

- Decision 19 of #4895 says 33, the count of the K0 record (revision 2).
  Since then, three kinds came into the seed table: Rotary Guided, Center
  Punch and Laser Profile.
- The intent of decision 19 is a full list. A list of 33 would leave three
  kinds out.

**Dropped.**

- List 33 and drop the three new kinds.

**Cost to change later.** None. A new kind adds one row.
