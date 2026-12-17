# 7480 - red main: the planner choice gets a class in the document copy's census

- **Cause.** #7226 added a census: each component type needs a class for the
  document copy. #7423 added the component `PlannerChoice` (#7382). Each was
  green alone. Together the census test names the missing class.
- **Chosen:** session-only, read by the post, not carried. The project file
  never holds the choice. The post reads it: `posting_sim` judges the kept
  parts of an operation again (`kept_rejudge`), and the stock simulation
  reads corner reliefs. Both go through `collect_job`, which refuses a kind
  by the planner choice. A copy without the choice could give a different
  answer. So a world that holds the choice is not copied, and its post runs
  in the window, as today.
- **Cost.** None for a person who never turned the setting on: the shell puts
  the component on the world only when the choice changes. After it was turned
  off again, the component stays with "off", and the post stays in the window
  until another document is open.
- **Dropped:** `post_reads: false` (one line, and wrong: the post reads it).
- **Dropped for now:** to carry the value to the copy. It is a small change in
  `Staged`. It can come with the background post (#7054 S3).
- **Cost to change later:** low.
