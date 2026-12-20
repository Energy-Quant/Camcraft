//! CamCraft milling shortcuts and catalog navigation using GPUI keyboard events.
use super::*;

impl Desktop {
    pub(in crate::ui) fn mill_key(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let k = &event.keystroke;
        let key = k.key.as_str();
        let ctrl = k.modifiers.control || k.modifiers.platform;
        if !k.modifiers.modified()
            && !self.draft.editing()
            && self.inspecting_stock()
            && self.stock_key(key, w, cx)
        {
            return true;
        }
        // Holding Enter after a field or catalog commit must not also build.
        if key == "enter" && event.is_held {
            return true;
        }
        let structural = ctrl
            && (matches!(key, "d" | "в" | "delete")
                || (k.modifiers.shift && matches!(key, "up" | "down")));
        if structural && event.is_held {
            return true;
        }
        let modal = self.pending.is_some() || self.wizard.is_some() || self.dialog;
        if key == "enter"
            && !self.draft.editing()
            && self.browser
            && !modal
            && self.draft.pending_op.is_some()
        {
            self.confirm_mill_pending(w, cx);
            return true;
        }
        let Some(job) = self.draft.job.as_ref() else {
            return false;
        };
        let expanded = self.draft.expanded(self.page);
        let cmd = if let Some(edit) = &mut self.draft.edit {
            match key {
                "escape" => Cmd::Cancel,
                "enter" => Cmd::Commit,
                _ => {
                    edit.type_key(k);
                    self.draft.error = None;
                    cx.notify();
                    return true;
                }
            }
        } else if ctrl {
            match key {
                "z" | "я" if !k.modifiers.shift => Cmd::Apply(Command::Undo),
                "y" | "н" | "z" | "я" => Cmd::Apply(Command::Redo),
                "d" | "в" => Cmd::Apply(Command::Append),
                "up" | "down" if k.modifiers.shift => Cmd::Apply(if key == "up" {
                    Command::Earlier
                } else {
                    Command::Later
                }),
                "up" | "down" => {
                    let plan = job.plan();
                    let Some(index) = cycle(Some(plan.active), plan.operations.len(), key == "up")
                    else {
                        return true;
                    };
                    let Some(operation) = plan.operations.get(index) else {
                        return true;
                    };
                    Cmd::Apply(Command::Activate(operation.id))
                }
                "delete" => Cmd::Apply(Command::Remove),
                _ => return false,
            }
        } else if let Some(Extra::Options(which)) = expanded
            && matches!(key, "up" | "down" | "enter")
        {
            let options = which.indices(job.setup.cut);
            if key == "enter" {
                let Some(&index) = options.get(self.draft.cursor) else {
                    return true;
                };
                Cmd::Choose(which, index)
            } else {
                if let Some(row) = cycle(Some(self.draft.cursor), options.len(), key == "up") {
                    self.draft.cursor = row;
                    self.draft
                        .options_scroll
                        .scroll_to_item(row, ScrollStrategy::Nearest);
                    w.focus(&self.focus, cx);
                    cx.notify();
                }
                return true;
            }
        } else {
            match key {
                "escape" if expanded.is_some() || self.draft.pending_op.is_some() => Cmd::Cancel,
                "b" | "B" | "и" | "И" => Cmd::Assembly,
                "enter" => Cmd::Apply(Command::Build),
                "up" | "down" if self.page != Page::Stock => {
                    let index = self.draft.face_tree(job).next(job.setup.face, key == "up");
                    Cmd::Apply(Command::Select(index))
                }
                "[" | "]" | "х" | "ъ" | "t" | "T" | "е" | "Е" => {
                    let prev = matches!(key, "[" | "х") || k.modifiers.shift;
                    let Some(ix) = cycle(Some(job.setup.cut.tool), tooling::tools().len(), prev)
                    else {
                        return true;
                    };
                    Cmd::Choose(Choice::Tool, ix)
                }
                _ => return false,
            }
        };
        self.run_mill(cmd, w, cx);
        true
    }
}

pub(super) fn cycle(index: Option<usize>, count: usize, prev: bool) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match index.filter(|&i| i < count) {
        Some(i) if prev && i > 0 => i - 1,
        Some(i) if !prev && i < last => i + 1,
        _ if prev => last,
        _ => 0,
    })
}
