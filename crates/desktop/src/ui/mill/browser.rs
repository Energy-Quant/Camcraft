//! Body and face hierarchy from CamCraft's recognized faces, virtualized with GPUI.
use super::*;
use kit::{Icon, cap, icon, panel, row, small, strong};
use std::collections::BTreeMap;

enum Entry {
    Body { number: usize, count: usize },
    Face(usize),
}

// The draft is replaced with its part. Build the order once, keeping the original
// face indices for picks, commands and undo even if bodies are interleaved.
pub(super) struct FaceTree {
    rows: Vec<Entry>,
    order: Vec<usize>,
    positions: Vec<(usize, usize)>,
}

impl FaceTree {
    fn new(job: &Job) -> Self {
        let mut bodies = BTreeMap::<usize, Vec<usize>>::new();
        for (ix, face) in job.part.faces.iter().enumerate() {
            bodies.entry(face.body).or_default().push(ix);
        }
        let count = job.part.faces.len();
        let mut rows = Vec::with_capacity(count.saturating_add(bodies.len()));
        let mut order = Vec::with_capacity(count);
        let mut positions = vec![(0, 0); count];
        for (body, faces) in bodies {
            rows.push(Entry::Body {
                number: body.saturating_add(1),
                count: faces.len(),
            });
            for ix in faces {
                positions[ix] = (rows.len(), order.len());
                rows.push(Entry::Face(ix));
                order.push(ix);
            }
        }
        Self {
            rows,
            order,
            positions,
        }
    }

    pub(super) fn reveal(&self, face: usize, scroll: &UniformListScrollHandle) {
        if let Some(&(row, _)) = self.positions.get(face) {
            scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
    }

    pub(super) fn next(&self, face: Option<usize>, prev: bool) -> Option<usize> {
        let current = face
            .and_then(|ix| self.positions.get(ix))
            .map(|&(_, pos)| pos);
        self.order
            .get(cycle(current, self.order.len(), prev)?)
            .copied()
    }
}

impl Draft {
    pub(super) fn face_tree(&self, job: &Job) -> &FaceTree {
        self.tree.get_or_init(|| {
            let tree = FaceTree::new(job);
            if let Some(ix) = job.setup.face {
                tree.reveal(ix, &self.scroll);
            }
            tree
        })
    }
}

impl Desktop {
    pub(super) fn faces(&self, job: &Job, width: f32, cx: &mut Context<Self>) -> Div {
        let count = job.part.faces.len();
        let list = uniform_list(
            "face-list",
            self.draft.face_tree(job).rows.len(),
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                let Some(job) = this.draft.job.as_ref() else {
                    return Vec::new();
                };
                let tree = this.draft.face_tree(job);
                range
                    .filter_map(|index| match tree.rows.get(index)? {
                        Entry::Body { number, count } => Some(
                            row()
                                .h(px(30.))
                                .w_full()
                                .px(px(10.))
                                .gap(px(7.))
                                .bg(rgb(kit::HEAD))
                                .child(icon(Icon::Cube))
                                .child(
                                    strong(format!("Тело {number}"))
                                        .flex_1()
                                        .min_w_0()
                                        .truncate(),
                                )
                                .child(small(count.to_string())),
                        ),
                        Entry::Face(ix) => face_row(job, *ix, cx),
                    })
                    .collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.draft.scroll)
        .flex_1()
        .min_h_0();

        panel(width)
            .when(job.setup.axes == crate::post::Axes::Three, |el| {
                el.child(self.operations(job, cx))
            })
            .child(cap("Браузер", Icon::Browser).child(small(format!("Грани · {count}"))))
            .when(count == 0, |el| {
                el.child(small("Грани не распознаны").p(px(12.)))
            })
            .child(list)
    }
}

fn face_row(job: &Job, ix: usize, cx: &mut Context<Desktop>) -> Option<Div> {
    let face = job.part.faces.get(ix)?;
    let on = job.setup.face == Some(ix);
    let (name, state) = if face.eligible {
        (
            format!("Верхняя · {}", ix.saturating_add(1)),
            format!("Z {:.2}", face.z),
        )
    } else if face.normal[2].abs() < 1e-10 {
        (
            format!("Стенка {}", ix.saturating_add(1)),
            "Осмотр".to_owned(),
        )
    } else {
        (
            format!("Грань {}", ix.saturating_add(1)),
            "Осмотр".to_owned(),
        )
    };
    let description = format!(
        "Тело {}, {name}, {state}, {:.1} мм², Z {:.2} мм, внутренних контуров {}",
        face.body.saturating_add(1),
        face.area,
        face.z,
        face.holes
    );
    let entry = button(("face-row", ix), description, on, cx, move |d, w, c| {
        d.run_mill(Cmd::Apply(Command::Select(Some(ix))), w, c)
    })
    .w_full()
    .h(px(30.))
    .rounded(px(0.))
    .pl(px(22.))
    .pr(px(10.))
    .gap(px(7.))
    .bg(rgb(if on { kit::SELECTED } else { kit::PANEL }))
    .border_l_2()
    .border_color(rgb(if on { kit::BLUE } else { kit::PANEL }))
    .child(icon(Icon::Face))
    .child(div().min_w_0().flex_1().truncate().child(name))
    .child(small(state).when(face.eligible, |el| el.text_color(rgb(kit::SOFT))));
    Some(div().w_full().h(px(30.)).child(entry))
}
