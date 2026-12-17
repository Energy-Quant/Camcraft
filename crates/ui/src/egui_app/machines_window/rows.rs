//! #6570: the rows of the machine library: the catalogue searched, filtered
//! by source, sorted and grouped by machine kind, with each cell's words
//! ready to draw. Built when an input changes (the catalogue, the mounted
//! machine, the search, the source or the order), never on a still frame.
//! Display only: a row carries its index into the catalogue, so an action
//! always reads the machine that the row shows.
//! Provenance: our own view over `camcraft_app::machine::library`; no
//! HSMWorks material involved.

use std::sync::Arc;

use camcraft_app::machine::library::{MachineEntry, MachineSource};
use camcraft_app::machine::Kind;
use camcraft_app::setup_mount::MachineUse;
use solidcraft_ui_kit::natural_cmp;

use crate::egui_app::library_view::{Browse, matches, sort};
use crate::egui_app::machines_pane::{row_label, session_suffix, verdict};
use crate::state::State;

/// The source segments, in the order of [`Browse::source`].
pub(crate) const SOURCES: [&str; 4] = ["All", "Shipped", "Mine", "In project"];
const SHIPPED: usize = 1;
const MINE: usize = 2;
const IN_PROJECT: usize = 3;

/// The group rows: each machine kind, then the files that state none (a
/// file that does not read).
pub(crate) const GROUPS: [(Option<Kind>, &str); 9] = [
    (Some(Kind::Mill), "Mill"),
    (Some(Kind::Lathe), "Lathe"),
    (Some(Kind::MillTurn), "Mill-turn"),
    (Some(Kind::Plasma), "Plasma"),
    (Some(Kind::Waterjet), "Waterjet"),
    (Some(Kind::Laser), "Laser"),
    (Some(Kind::WireEdm), "Wire EDM"),
    (Some(Kind::SinkerEdm), "Sinker EDM"),
    (None, "Kind not known"),
];

/// The columns: the place of a cell's text in [`Row::cells`].
pub(crate) const NAME: usize = 0;
pub(crate) const AXES: usize = 1;
pub(crate) const UNITS: usize = 2;
pub(crate) const POST: usize = 3;
pub(crate) const STATE: usize = 4;

/// One machine of the list.
#[derive(Clone, Debug)]
pub struct Row {
    /// Its index into the catalogue (`MachinesPane::list`).
    pub index: usize,
    /// Its accessible name (`row_label`).
    pub key: String,
    pub cells: [String; 5],
    /// Whether the file fails validation.
    pub refused: bool,
    /// Whether it is the active setup's machine now.
    pub in_use: bool,
    /// Where it comes from (the hover text of the name).
    pub from: String,
    /// "vendor · kind · units · control", each where the file states it.
    pub about: String,
    /// The validation line.
    pub verdict: String,
}

/// One kind's rows.
#[derive(Clone, Debug)]
pub struct Group {
    /// Its place in [`GROUPS`].
    pub slot: usize,
    pub rows: Vec<Row>,
}

/// What the list draws.
#[derive(Clone, Debug, Default)]
pub struct View {
    pub groups: Vec<Group>,
    /// The line under the list.
    pub count: String,
    /// The group that is open at the start: the kind of the machine in use.
    pub first: usize,
}

impl View {
    /// The row of catalogue entry `index`, with its group, if it passes the
    /// search and the source filter.
    pub fn row(&self, index: usize) -> Option<(usize, &Row)> {
        self.groups.iter().find_map(|g| g.rows.iter().find(|r| r.index == index).map(|r| (g.slot, r)))
    }
}

/// Everything that the view is built from.
#[derive(Debug)]
struct Key {
    list: Arc<Vec<MachineEntry>>,
    /// The machines in use: a new `Arc` when one of them changes.
    used: Arc<MachineUse>,
    query: String,
    source: usize,
    order: sort::Order,
}

/// The view as last built: one entry, replaced when an input changes.
#[derive(Debug, Default)]
pub struct Cache {
    key: Option<Key>,
    view: Arc<View>,
    /// How many times the view was built (the frame-cost tests read it).
    pub builds: u64,
}

#[cfg(test)]
impl Cache {
    /// The view that the last frame drew.
    pub(crate) fn view(&self) -> Arc<View> {
        Arc::clone(&self.view)
    }
}

/// The view for the catalogue and what the user browses by now. Runs after
/// the pane's `refresh`, which keeps the catalogue and the machines in use.
pub(crate) fn view(state: &mut State) -> Arc<View> {
    let Some(list) = state.machines_pane.list.clone() else { return Arc::default() };
    let p = &mut state.machines_pane;
    let used = Arc::clone(&p.used);
    let browse = &p.browse;
    let same = p.rows.key.as_ref().is_some_and(|k| {
        Arc::ptr_eq(&k.list, &list)
            && Arc::ptr_eq(&k.used, &used)
            && k.query == browse.query
            && k.source == browse.source
            && k.order == browse.order
    });
    if !same {
        p.rows.view = Arc::new(build(&list, &used.mounted, &used.paths, browse));
        p.rows.builds = p.rows.builds.saturating_add(1);
        p.rows.key = Some(Key { list, used, query: browse.query.clone(), source: browse.source, order: browse.order });
    }
    Arc::clone(&p.rows.view)
}

/// The place of `kind` in [`GROUPS`].
pub(crate) fn slot_of(kind: Option<Kind>) -> usize {
    GROUPS.iter().position(|(k, _)| *k == kind).unwrap_or(GROUPS.len() - 1)
}

fn build(list: &[MachineEntry], mounted: &str, project: &[String], browse: &Browse) -> View {
    let query = browse.query.to_lowercase();
    let mut rows: Vec<(usize, Row)> = Vec::new();
    for (index, e) in list.iter().enumerate() {
        let shown = match browse.source {
            SHIPPED => matches!(e.source, MachineSource::Builtin(_)),
            MINE => matches!(e.source, MachineSource::File(_)),
            IN_PROJECT => project.contains(&e.source.mount_path()),
            _ => true,
        };
        if !shown {
            continue;
        }
        let slot = slot_of(e.kind);
        let row = row(index, e, e.source.mount_path() == mounted);
        let text = [row.cells[NAME].as_str(), GROUPS[slot].1, &row.cells[AXES], &row.cells[POST], &row.about].join("\n");
        if matches(&text.to_lowercase(), &query) {
            rows.push((slot, row));
        }
    }
    // The listed order: the name, in natural order.
    rows.sort_by(|(_, a), (_, b)| natural_cmp(&a.cells[NAME], &b.cells[NAME]).then_with(|| a.key.cmp(&b.key)));
    sort::apply(&mut rows, browse.order, |(_, r), column| r.cells.get(column).map_or("", String::as_str));
    let mut groups: Vec<Group> = (0..GROUPS.len()).map(|slot| Group { slot, rows: Vec::new() }).collect();
    let (shown, refused) = (rows.len(), rows.iter().filter(|(_, r)| r.refused).count());
    for (slot, row) in rows {
        if let Some(g) = groups.get_mut(slot) {
            g.rows.push(row);
        }
    }
    groups.retain(|g| !g.rows.is_empty());
    let all = if browse.filters() { format!("{shown} of {} machines", list.len()) } else { format!("{shown} machines") };
    let in_use = list.iter().find(|e| e.source.mount_path() == mounted);
    View {
        groups,
        count: if refused == 0 { all } else { format!("{all} - {refused} refused") },
        first: in_use.map_or(0, |e| slot_of(e.kind)),
    }
}

/// A fact of the sheet's first group that the file states.
fn stated<'a>(e: &'a MachineEntry, label: &str) -> Option<&'a str> {
    let rows = &e.groups.first()?.rows;
    rows.iter().find(|(l, _)| l == label).map(|(_, v)| v.as_str()).filter(|v| !v.is_empty() && *v != "not stated")
}

fn row(index: usize, e: &MachineEntry, in_use: bool) -> Row {
    let mut axes = e.axes.concat();
    axes.push_str(&e.rotaries.concat());
    let state = if !e.is_valid() {
        "refused"
    } else if in_use {
        "in use"
    } else if session_suffix(&e.source).is_empty() {
        ""
    } else {
        "this session"
    };
    let kind = e.kind.map(|k| GROUPS[slot_of(Some(k))].1);
    let about: Vec<&str> = [stated(e, "Vendor"), kind, Some(e.units), stated(e, "Control")].into_iter().flatten().collect();
    Row {
        index,
        key: row_label(e),
        cells: [e.name.clone(), axes, e.units.to_owned(), e.named_post.clone().unwrap_or_default(), state.to_owned()],
        refused: !e.is_valid(),
        in_use,
        from: e.source.label(),
        about: about.join(" · "),
        verdict: verdict(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use camcraft_app::machine::library::builtins;
    use solidcraft_ui_kit::Sort;

    fn names(view: &View) -> Vec<&str> {
        view.groups.iter().flat_map(|g| g.rows.iter().map(|r| r.cells[NAME].as_str())).collect()
    }

    /// Each row of each search and order names the catalogue entry that its
    /// index points at, and no machine is lost or doubled.
    #[test]
    fn each_row_keeps_the_index_of_its_own_machine_in_every_order() {
        let list = builtins();
        for column in [NAME, AXES, UNITS, POST, STATE] {
            for sort in [Sort::Listed, Sort::Ascending, Sort::Descending] {
                let browse = Browse { order: sort::Order { column, sort }, ..Default::default() };
                let view = build(&list, "", &[], &browse);
                let mut seen: Vec<usize> = Vec::new();
                for (g, r) in view.groups.iter().flat_map(|g| g.rows.iter().map(move |r| (g, r))) {
                    let e = &list[r.index];
                    assert_eq!((&r.cells[NAME], &r.key), (&e.name, &row_label(e)));
                    assert_eq!(GROUPS[g.slot].0, e.kind, "{} stands in its kind's group", e.name);
                    seen.push(r.index);
                }
                seen.sort_unstable();
                assert_eq!(seen, (0..list.len()).collect::<Vec<_>>(), "column {column} {sort:?}");
            }
        }
    }

    #[test]
    fn the_search_reads_name_kind_axes_post_and_vendor() {
        let list = builtins();
        let hits = |query: &str| {
            let browse = Browse { query: query.to_owned(), ..Default::default() };
            let view = build(&list, "", &[], &browse);
            (names(&view).into_iter().map(str::to_owned).collect::<Vec<_>>(), view.count)
        };
        let (picomax, count) = hits("PICOMAX");
        assert_eq!(picomax, ["Fehlmann Picomax 55 (iTNC 530)"]);
        assert_eq!(count, format!("1 of {} machines", list.len()));
        assert!(hits("klartext").0.contains(&picomax[0]), "the post");
        let lathes = list.iter().filter(|e| e.kind == Some(Kind::Lathe)).count();
        assert!(hits("lathe").0.len() >= lathes, "the kind");
        assert!(hits("no such machine").0.is_empty());
    }

    #[test]
    fn the_sources_split_the_catalogue_and_the_states_say_one_word() {
        let mut list = builtins();
        let file = MachineSource::File("shop.mch".into());
        list.push(MachineEntry::from_text("Shop", file.clone(), "{}"));
        let shown = |source: usize, mounted: &str, project: &[String]| {
            let browse = Browse { source, ..Default::default() };
            let view = build(&list, mounted, project, &browse);
            names(&view).len()
        };
        assert_eq!(shown(SHIPPED, "", &[]), list.len() - 1);
        assert_eq!(shown(MINE, "", &[]), 1);
        assert_eq!(shown(IN_PROJECT, "", &[]), 0);
        assert_eq!(shown(IN_PROJECT, "", &[file.mount_path()]), 1);
        let mounted = list[0].source.mount_path();
        let view = build(&list, &mounted, &[], &Browse::default());
        assert_eq!(view.row(0).map(|(_, r)| r.cells[STATE].as_str()), Some("in use"));
        assert_eq!(view.row(1).map(|(_, r)| r.cells[STATE].as_str()), Some(""));
        assert_eq!(view.row(list.len() - 1).map(|(_, r)| (r.cells[STATE].as_str(), r.refused)), Some(("refused", true)));
        assert_eq!(view.count, format!("{} machines - 1 refused", list.len()));
    }

    /// A file that does not read states no kind: it has a group of its own,
    /// the last one, and the search finds it there.
    #[test]
    fn a_file_without_a_kind_stands_in_the_last_group() {
        let mut list = builtins();
        list.push(MachineEntry::from_text("Broken", MachineSource::File("broken.mch".into()), "{"));
        let last = list.len() - 1;
        assert_eq!(list[last].kind, None);
        let view = build(&list, "", &[], &Browse::default());
        assert_eq!(view.row(last).map(|(slot, _)| GROUPS[slot]), Some((None, "Kind not known")));
        let group = view.groups.last().expect("groups");
        assert_eq!((group.slot, group.rows.len()), (GROUPS.len() - 1, 1), "it stands alone, under the kinds");
        let found = build(&list, "", &[], &Browse { query: "kind not known".to_owned(), ..Default::default() });
        assert_eq!(found.groups.iter().flat_map(|g| &g.rows).map(|r| r.index).collect::<Vec<_>>(), [last]);
    }

    /// One state word for each row: "refused" is stronger than "in use", and
    /// "in use" is stronger than "this session".
    #[test]
    fn refused_wins_over_in_use_and_in_use_over_this_session() {
        let name = "unit-6570-session.mch";
        let text = camcraft_app::posting::builtin_machine_text("Lathe").expect("shipped");
        camcraft_app::session_files::add_machine(name, text, |t| camcraft_app::machine::parse_mch(t).map_err(|e| e.to_string())).expect("the session keeps it");
        let of = |text: &str| MachineEntry::from_text("Mine", MachineSource::File(name.into()), text);
        let state = |e: &MachineEntry, in_use: bool| row(0, e, in_use).cells[STATE].clone();
        assert!(of(text).is_valid() && !of("{}").is_valid());
        assert_eq!(state(&of(text), false), "this session");
        assert_eq!(state(&of(text), true), "in use");
        assert_eq!(state(&of("{}"), true), "refused");
        assert_eq!(state(&of("{}"), false), "refused");
    }
}
