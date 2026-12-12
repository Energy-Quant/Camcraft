## #6030 - A program station budget for the NC rapid check

- **What was decided**: `simulate_and_check_rapids` keeps a program budget of 8192 column-scan stations. A station whose disc window is at or below the rapid, read from the dexel tiles, is judged clear and spends nothing. When the budget is spent, that rapid and every later rapid are `Warning::RapidNotJudged` ("not judged"), which holds the post. A segment that asks for more than `MAX_STATIONS` samples is the same warning, not `RapidInStock`.
- **Why**: The check added for #5770 bounded stations per segment only. A program of low rapids over a cleared floor scanned every column of every station. The review of #5843 measured 5.04 s at cell 0.25 mm and more than 8 minutes at cell 0.05 mm for 200 rapids of 100 mm, with no hit. An unjudged rapid must not be reported as a stock hit and must not be reported as clean.
- **What was considered and dropped**:
  - Raising only the per-segment cap: the hang is many segments, each under the cap.
  - Reporting the over-budget case as `RapidInStock`: that text says the rapid hits stock. The review asked for a different message.
  - Stopping the cleared-floor case with the budget alone: those rapids are clear, and the tile window proves it without a column scan.
- **Cost to change later**: Low. The budget is one constant in `nc_rapids.rs`. The warning is one variant.
