// Inspection defect grading + repair prioritisation from caller-supplied
// findings (CCTV/manual). Original implementation; concept only from
// international MIT examples. Non-MIT projects (e.g. AGPL sewer CCTV AI,
// licence-unclear defect datasets) were excluded: no code/data copied.
// No image analysis here; findings need human sign-off before repair.
use axum::{http::StatusCode, response::{IntoResponse, Json}};
use serde::Deserialize;
#[derive(Deserialize, Clone)]
pub struct Finding { pub id: String, #[serde(default)] pub asset_type: Option<String>,
  #[serde(default)] pub defect_code: Option<String>, #[serde(default)] pub severity: Option<f64>,
  #[serde(default)] pub extent_pct: Option<f64>, #[serde(default)] pub distance_m: Option<f64>,
  #[serde(default)] pub age_years: Option<f64>, #[serde(default)] pub criticality: Option<f64> }
#[derive(Deserialize)]
pub struct AssessInput { pub findings: Vec<Finding>, #[serde(default)] pub human_approved: bool }
fn grade(score: f64) -> &'static str { if score >= 80.0 {"critical"} else if score >= 60.0 {"major"} else if score >= 40.0 {"moderate"} else if score >= 20.0 {"minor"} else {"monitor"} }
fn action(g: &str) -> &'static str { match g { "critical" => "immediate_repair_candidate", "major" => "scheduled_repair_candidate", "moderate" => "plan_repair_or_reinspect", "minor" => "monitor_next_cycle", _ => "routine_monitoring" } }
pub fn compute(i: &AssessInput) -> Result<serde_json::Value, String> {
  if i.findings.is_empty() { return Err("cannot_judge: need at least one finding".into()) }
  let mut items = vec![];
  for f in &i.findings {
    let (Some(sev), Some(code)) = (f.severity, f.defect_code.clone()) else {
      items.push(serde_json::json!({"id":f.id,"status":"cannot_judge","note":"missing severity or defect_code; not proof asset is sound"})); continue };
    if !(1.0..=5.0).contains(&sev) { items.push(serde_json::json!({"id":f.id,"status":"cannot_judge","note":"severity must be 1-5"})); continue }
    // transparent weights: severity 60, extent 20, criticality 10, age 10; missing parts listed, renormalised
    let mut num = sev / 5.0 * 60.0; let mut den = 60.0; let mut missing = vec![];
    match f.extent_pct { Some(e) if (0.0..=100.0).contains(&e) => { num += e / 100.0 * 20.0; den += 20.0; } _ => missing.push("extent_pct") }
    match f.criticality { Some(c) if (0.0..=10.0).contains(&c) => { num += c / 10.0 * 10.0; den += 10.0; } _ => missing.push("criticality") }
    match f.age_years { Some(a) if a >= 0.0 => { num += (a / 50.0).min(1.0) * 10.0; den += 10.0; } _ => missing.push("age_years") }
    let score = num / den * 100.0; let g = grade(score);
    items.push(serde_json::json!({"id":f.id,"asset_type":f.asset_type,"defect_code":code,"distance_m":f.distance_m,
      "priority_score":(score*10.0).round()/10.0,"grade":g,"recommended_action":action(g),"missing_inputs":missing,
      "work_order_status": if i.human_approved {"approved_by_human"} else {"pending_human_approval"}}));
  }
  items.sort_by(|a,b| b["priority_score"].as_f64().unwrap_or(-1.0).partial_cmp(&a["priority_score"].as_f64().unwrap_or(-1.0)).unwrap());
  Ok(serde_json::json!({"method":"transparent weighted defect grading (severity/extent/criticality/age), renormalised over known inputs",
    "findings":items,"evidence":"caller_supplied","image_analysis":false,
    "note_zh":"僅供巡檢修繕排序，缺陷判定與工單須人工簽核；cannot_judge 不代表設施完好",
    "note_en":"Repair prioritisation aid only; defect calls and work orders need human sign-off; cannot_judge is not proof an asset is sound"}))
}
pub async fn api_assess(Json(i): Json<AssessInput>) -> impl IntoResponse {
  match compute(&i) { Ok(v) => Json(v).into_response(),
    Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response() } }
#[cfg(test)] mod tests { use super::*;
  fn f(sev: Option<f64>) -> Finding { Finding{id:"a".into(),asset_type:Some("sewer".into()),defect_code:Some("crack".into()),severity:sev,extent_pct:Some(50.0),distance_m:Some(12.0),age_years:Some(30.0),criticality:Some(8.0)} }
  #[test] fn grades_and_sorts(){ let o=compute(&AssessInput{findings:vec![f(Some(2.0)),f(Some(5.0))],human_approved:false}).unwrap();
    assert_eq!(o["findings"][0]["grade"],"critical"); assert_eq!(o["findings"][0]["work_order_status"],"pending_human_approval"); }
  #[test] fn missing_cannot_judge(){ let o=compute(&AssessInput{findings:vec![f(None)],human_approved:false}).unwrap();
    assert_eq!(o["findings"][0]["status"],"cannot_judge"); }
  #[test] fn empty_err(){ assert!(compute(&AssessInput{findings:vec![],human_approved:false}).is_err()); } }
