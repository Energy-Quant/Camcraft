//! Pure bridge to the review model's table sweep. No machine or program state.
use boa_engine::{Context, JsResult, JsString, JsValue};
pub(super) fn host_call(_: &JsValue, args: &[JsValue], ctx: &mut Context) -> JsResult<JsValue> {
    let ask = match args.first() {
        Some(v) => v.to_string(ctx)?.to_std_string_escaped(),
        None => String::new(),
    };
    let bounds = serde_json::from_str::<([f64; 5], [f64; 5], f64)>(&ask)
        .ok()
        .and_then(|(p, q, h)| crate::kinematics::ac_sweep::bounds(p, q, h));
    Ok(JsValue::from(JsString::from(
        serde_json::json!(bounds).to_string().as_str(),
    )))
}
