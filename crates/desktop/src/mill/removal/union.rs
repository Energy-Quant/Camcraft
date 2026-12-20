//! Pointwise union oracle for the planar stock workflow, from the CamCraft B3/F1.2 design.
use super::*;
use crate::mill::{Command, Origin, StockSpec};
use crate::strategy::Strategy;
use crate::surfaces::{demo, recognize};

fn solo(strategy: Strategy, origin: Origin) -> Job {
    let mut job = Job::new(Arc::new(recognize(&demo().meshes).unwrap()));
    job.apply(Command::Stock(StockSpec {
        side_mm: 0.,
        origin,
    }))
    .unwrap();
    job.apply(Command::Strategy(strategy)).unwrap();
    job.apply(Command::Build).unwrap();
    job
}

fn end(job: &Job) -> Request {
    Request::new(job, job.motion.unwrap().moves)
        .unwrap()
        .with_comparison(Some(0.05))
}

#[test]
fn each_grid_preserves_the_union_not_the_sum_of_two_sweeps() {
    let mut job = solo(Strategy::Parallel, Origin::Corner);
    let first = end(&job);
    let other = end(&solo(Strategy::Cross, Origin::Center));
    job.apply(Command::Append).unwrap();
    let input = Request::new(&job, 0).unwrap().compute().unwrap();
    assert_eq!(input.operation_mm3, 0.);
    assert_eq!(input.seconds, 0.);
    assert!(input.tip.is_none());
    job.apply(Command::Strategy(Strategy::Cross)).unwrap();
    job.apply(Command::Build).unwrap();
    let both = end(&job);
    for (pitch, phase) in [
        (0.3125, Phase::Centered),
        (0.15625, Phase::Centered),
        (0.3125, Phase::Shifted),
    ] {
        let x = first.prepare_at(pitch, phase).unwrap().dex;
        let y = other.prepare_at(pitch, phase).unwrap().dex;
        let xy = both.prepare_at(pitch, phase).unwrap().dex;
        assert_eq!((x.nx, x.ny, x.x0, x.y0), (xy.nx, xy.ny, xy.x0, xy.y0));
        let mut extra = 0;
        let mut overlap = 0;
        for k in 0..x.cells() {
            let (a, b) = (x.top_at(k), y.top_at(k));
            assert_eq!(xy.top_at(k), a.min(b), "grid {pitch}, cell {k}");
            extra += usize::from(b < a);
            overlap += usize::from(a < 0. && b < 0.);
        }
        assert!(extra > 0 && overlap > 0);
    }
    let x = first.compute().unwrap();
    let y = other.compute().unwrap();
    let xy = both.compute().unwrap();
    assert_eq!(input.remaining_mm3, x.remaining_mm3);
    assert_eq!(input.removed_mm3, x.removed_mm3);
    assert!(xy.operation_mm3 > 0. && xy.operation_mm3 < y.removed_mm3);
    assert!((xy.operation_mm3 + xy.remaining_mm3 - x.remaining_mm3).abs() < 1e-6);
    assert_eq!(xy.seconds, y.seconds);
    job.apply(Command::Append).unwrap();
    job.apply(Command::Build).unwrap();
    let repeat = end(&job).compute().unwrap();
    assert_eq!(repeat.operation_mm3, 0.);
    assert_eq!(repeat.remaining_mm3, xy.remaining_mm3);
    assert_eq!(repeat.comparison, xy.comparison);
    assert_eq!(repeat.seconds, xy.seconds);
    println!(
        "mm3: X={}, Y alone={}, Y after X={}, union={}, repeat Y={}, remaining={}",
        x.removed_mm3,
        y.removed_mm3,
        xy.operation_mm3,
        xy.removed_mm3,
        repeat.operation_mm3,
        repeat.remaining_mm3
    );
}

#[test]
fn predecessor_with_a_different_flat_tool_remains_the_input_at_step_zero() {
    let base = Job::new(Arc::new(recognize(&demo().meshes).unwrap()));
    let original = base.setup.cut;
    let original_tool = &tooling::tools()[original.tool];
    let (alternate_index, alternate_cut) = tooling::tools()
        .iter()
        .enumerate()
        .filter(|(_, tool)| {
            tool.flat && tool.diameter != original_tool.diameter && tool.diameter / 6. >= 0.3125
        })
        .find_map(|(index, _)| {
            tooling::preset(index, original.material)
                .ok()
                .filter(|preset| preset.ap <= tooling::tools()[index].flute)
                .map(|preset| (index, preset))
        })
        .expect("каталог должен содержать подходящую плоскую фрезу другого диаметра");
    let make = || {
        let mut job = Job::new(Arc::new(recognize(&demo().meshes).unwrap()));
        job.apply(Command::Cut(alternate_cut)).unwrap();
        job.apply(Command::Build).unwrap();
        job
    };
    let standalone = make();
    let mut chain = make();
    let reference = Request::new(&standalone, standalone.motion.unwrap().moves)
        .unwrap()
        .with_comparison(Some(0.05))
        .compute()
        .unwrap();
    chain.apply(Command::Append).unwrap();
    let restore = tooling::preset(original.tool, original.material).unwrap();
    chain.apply(Command::Cut(restore)).unwrap();
    assert_ne!(
        tooling::tools()[chain.setup.cut.tool].diameter,
        tooling::tools()[alternate_index].diameter
    );
    let input = Request::new(&chain, 0)
        .unwrap()
        .with_comparison(Some(0.05))
        .compute()
        .unwrap();
    assert_eq!(input.operation_mm3, 0.);
    assert_eq!(input.remaining_mm3, reference.remaining_mm3);
    assert_eq!(input.comparison, reference.comparison);

    let mut broken = make();
    broken.apply(Command::Append).unwrap();
    broken.apply(Command::Activate(1)).unwrap();
    broken.apply(Command::Clear).unwrap();
    broken.apply(Command::Activate(2)).unwrap();
    let error = Request::new(&broken, 0).err().unwrap();
    assert!(error.contains("010"));
}
