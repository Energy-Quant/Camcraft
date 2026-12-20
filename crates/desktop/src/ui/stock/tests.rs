//! Regression cases for the CamCraft dexel UI's transient requests and workspace switches.
use super::*;
use crate::ui::{guide::Next, mill::Draft};

fn frame() -> Frame {
    Frame {
        overlay: Arc::default(),
        step: 0,
        total: 0,
        pitch: 1.,
        remaining_mm3: 1.,
        removed_mm3: 0.,
        tip: None,
        seconds: 0.,
        operation_mm3: 0.,
        comparison: None,
    }
}

fn request(state: &mut Inspection, view: StockView) -> Arc<()> {
    state.request(view);
    state.ticket.clone().unwrap()
}

#[test]
fn same_step_after_clear_rejects_old_result_and_old_error() {
    let mut state = Inspection::default();
    let blank = StockView::default().at(Some(0));
    let old = request(&mut state, blank);
    state = Inspection::default();
    let new = request(&mut state, blank);
    state.finish(&old, Ok(frame()));
    state.finish(&old, Err("старый расчёт".into()));
    assert!(state.pending() && state.frame.is_none() && state.error.is_none());
    state.finish(&new, Err("новый расчёт".into()));
    assert!(!state.pending());
    assert_eq!(state.error.as_deref(), Some("новый расчёт"));
}

#[test]
fn comparison_and_threshold_supersede_pending_work_even_without_a_path() {
    let mut state = Inspection::default();
    let blank = StockView::default().at(Some(0));
    let first = request(&mut state, blank);
    state.finish(&first, Ok(frame()));
    assert!(state.frame.is_some() && state.advice(0).is_none());
    let old = request(&mut state, blank);
    assert!(state.frame.is_none());
    assert_eq!(state.advice(0).unwrap().action, Next::Help);
    let map = blank.map(0, false);
    let initial = request(&mut state, map);
    let wide = map.map(0, true);
    let latest = request(&mut state, wide);
    state.finish(&old, Ok(frame()));
    state.finish(&initial, Err("устарело".into()));
    assert!(state.pending() && state.frame.is_none() && state.error.is_none());
    assert_eq!(state.position(), Some(0));
    assert_eq!(state.view.threshold.mm(), 0.1);
    assert_eq!(wide.threshold.next().mm(), 0.01);
    assert_eq!(wide.threshold.next().next().mm(), 0.05);
    state.finish(&latest, Err("карта недоступна".into()));
    assert!(!state.pending() && state.frame.is_none());
    assert_eq!(state.advice(0).unwrap().action, Next::ToggleMap);
    let retry = state.view.map(99, false);
    assert_eq!(retry.step, Some(0));
    assert!(!retry.compare);
    let new = request(&mut state, retry);
    state.finish(&new, Ok(frame()));
    assert!(state.error.is_none() && state.frame.is_some());
}

#[test]
fn replacing_a_running_request_cancels_only_the_old_flag() {
    let mut state = Inspection::default();
    let view = StockView::default().at(Some(0));
    let _old_ticket = request(&mut state, view);
    let old_cancel = state.cancel.clone().unwrap();
    let _new_ticket = request(&mut state, view);
    let new_cancel = state.cancel.clone().unwrap();
    assert!(old_cancel.load(std::sync::atomic::Ordering::Relaxed));
    assert!(!new_cancel.load(std::sync::atomic::Ordering::Relaxed));
}

#[test]
fn parked_view_remembers_nominal_and_reissues_a_fresh_ticket_for_a_map() {
    let mut draft = Draft::default();
    let map = StockView::default().map(30, true);
    for step in [0, 1, 15, 30] {
        let target = map.at(Some(step));
        assert!(target.compare && target.threshold == Threshold::Wide);
        let old = request(&mut draft.stock, target);
        draft.remember_stock(Page::Stock);
        draft.stock = Inspection::default();
        draft.remember_stock(Page::Home);
        let restored = draft.parked_stock.take().unwrap();
        assert_eq!(target, restored);
        draft.stock.request(restored);
        draft.stock.finish(&old, Ok(frame()));
        assert!(draft.stock.pending() && draft.stock.frame.is_none());
    }
    draft.stock.request(map.at(None));
    draft.remember_stock(Page::Stock);
    let nominal = draft.parked_stock.take().unwrap();
    draft.stock.request(nominal);
    assert!(!draft.stock.pending() && !nominal.compare);
    assert_eq!(draft.stock.position(), None);
    assert_eq!(nominal.threshold, Threshold::Wide);
    assert_eq!(draft.stock.advice(0).unwrap().action, Next::ToggleMap);
    assert_eq!(nominal.map(30, false).step, Some(30));
}
