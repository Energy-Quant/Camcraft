## #6122 - MCP tools for shared geometries

**What was decided.**

- Four tools run the commands of #5985 slice 1:
  - `create_shared_geometry {label?, picks}` runs `CreateGeometry`.
  - `rename_shared_geometry {name, label}` runs `RenameGeometry`.
  - `delete_shared_geometry {name}` runs `DeleteGeometry`.
  - `list_shared_geometries {}` is read-only.
- Each write is one History step, so `undo` and `redo` walk it.
- The names have the prefix `shared_`. Without it, an agent could mistake
  them for `set_operation_geometry` and `get_operation_geometry`.
- A row (`key`, `name`, `order`, `picks`) calls the label `name`, as the
  model group rows of `get_job` do. The schema and the tool description
  both say that `name` is the display label. The picks use `pick::picks_view`,
  the same rows that `get_operation_geometry` returns.
- Refusals: no geometry UI exists yet, so a refusal is the command's own
  text, passed on with `to_string()`.
  - An empty `picks` array reaches `CreateGeometry`, which refuses it in its
    own words.
  - `name` is resolved to the key only when it is the label of a geometry.
    Any other name goes unchanged to the command as the key. An unknown
    name gets the command's `NotFound` text, and a model name gets the
    command's "'X' is not a geometry" text.
- Each pick goes through the MCP pick parser (`pick::pick_on` with
  `req_pick_target`, now `pub(super)`). This is the parser of the #692
  pickable check, and every MCP pick list uses it. The parser and the
  command's `valid_pick` don't accept exactly the same picks, so the
  parser's text comes first in these cases:
  - a missing or non-array `picks`;
  - a pick that is not a `{model, id}` object, or that has a malformed id;
  - an unknown entity ("no model named ...");
  - an entity that is neither a part model nor a DXF profile;
  - a fixture;
  - a feature that a click could not land on.

  A pick that passes the parser is then checked by `valid_pick` inside the
  command. Exact repeats pass the parser, and the command drops them.
- Placement:
  - `mcp/mod.rs` (405 lines) and `mcp/tools.rs` (426 lines) are over 400
    lines, so they must not grow. The new module is therefore a child of
    `model_group_tools`, which gets `all()`, as `post_tools::all()` and
    `component_tools::all()` do. The two are the Browser's named sections.
  - The tests follow the same rule: they are a child of `tests/mcp/model_groups.rs`.

**Open item.** The issue asks that the camcraft-mcp skill names the tools.
The skill files (`.claude/skills/camcraft-mcp/SKILL.md` and its
`.agents/` copy) are process files, and this job may not change them. A
follow-up with `Process change: yes` should add the four tools to the
skill's tool table. The generated reference (`docs/agents/mcp-tools.md`),
the guide and the local prompt name them already.

**Dropped.**
- A `shared_geometries` key in `get_job`: `job.rs` is 470 lines, and the
  issue asks for a list tool.
- MCP-side refusal texts for the cases above that the command refuses
  itself.

**Cost to change later.** The tool names and the row shape are public MCP
surface. A rename needs the reference to be regenerated and the guide and
the skill to be edited. The later delete rules of #5985 (refuse while
linked, "Detach all") change `DeleteGeometry`, and the tool passes them on
unchanged.
