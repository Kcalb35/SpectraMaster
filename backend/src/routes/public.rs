use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    db::{self, ProblemDetail, ProblemFilter, ProblemKind, ProblemListResponse, SortOrder, Stats},
    error::AppError,
    formula::Formula,
    AppState,
};

#[derive(Debug, Deserialize, Default)]
pub struct ListQuery {
    pub kind: Option<String>,
    pub q: Option<String>,
    pub formula: Option<String>,
    pub no_formula: Option<bool>,
    pub no_peak: Option<bool>,
    pub peak_min: Option<f64>,
    pub peak_max: Option<f64>,
    pub sort: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    // Optional explicit element overrides
    pub c: Option<i32>,
    pub h: Option<i32>,
    pub o: Option<i32>,
    pub n: Option<i32>,
    pub f: Option<i32>,
    pub si: Option<i32>,
    pub p: Option<i32>,
    pub s: Option<i32>,
    pub cl: Option<i32>,
    pub br: Option<i32>,
    pub i: Option<i32>,
}

pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

pub async fn stats(State(state): State<AppState>) -> Result<Json<Stats>, AppError> {
    let conn = state.pool.get()?;
    let stats = db::get_stats(&conn)?;
    Ok(Json(stats))
}

pub async fn list_problems(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<ProblemListResponse>, AppError> {
    let kind = match query.kind.as_deref().unwrap_or("all") {
        "" | "all" => ProblemKind::All,
        "nmr" => ProblemKind::Nmr,
        "mass" => ProblemKind::Mass,
        "both" => ProblemKind::Both,
        other => return Err(AppError::bad_request(format!("无效的题目类型: {other}"))),
    };

    let sort = match query.sort.as_deref().unwrap_or("id_asc") {
        "" | "id_asc" => SortOrder::IdAsc,
        "id_desc" => SortOrder::IdDesc,
        "carbon_asc" => SortOrder::CarbonAsc,
        "peak_asc" => SortOrder::PeakAsc,
        other => return Err(AppError::bad_request(format!("无效的排序方式: {other}"))),
    };

    let no_formula = query.no_formula.unwrap_or(false);
    let has_element_override = [
        query.c, query.h, query.o, query.n, query.f, query.si, query.p, query.s, query.cl,
        query.br, query.i,
    ]
    .iter()
    .any(Option::is_some);

    let formula = if no_formula {
        None
    } else if let Some(raw_f) = query.formula.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(Formula::parse(raw_f).map_err(AppError::bad_request)?)
    } else if has_element_override {
        let f = Formula {
            c: query.c.unwrap_or(0),
            h: query.h.unwrap_or(0),
            o: query.o.unwrap_or(0),
            n: query.n.unwrap_or(0),
            f: query.f.unwrap_or(0),
            si: query.si.unwrap_or(0),
            p: query.p.unwrap_or(0),
            s: query.s.unwrap_or(0),
            cl: query.cl.unwrap_or(0),
            br: query.br.unwrap_or(0),
            i: query.i.unwrap_or(0),
        };
        if !f.is_valid() {
            return Err(AppError::bad_request("元素数量不能为负数"));
        }
        Some(f)
    } else {
        None
    };

    if let (Some(min_p), Some(max_p)) = (query.peak_min, query.peak_max) {
        if min_p > max_p {
            return Err(AppError::bad_request("离子峰最小值不能大于最大值"));
        }
    }

    let filter = ProblemFilter {
        kind,
        no_formula,
        formula,
        no_peak: query.no_peak.unwrap_or(false),
        peak_min: query.peak_min,
        peak_max: query.peak_max,
        q: query.q.filter(|s| !s.trim().is_empty()),
        sort,
        page: query.page.unwrap_or(1),
        page_size: query.page_size.unwrap_or(20),
    };

    let conn = state.pool.get()?;
    let res = db::list_problems(&conn, &filter)?;
    Ok(Json(res))
}

pub async fn get_problem(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<ProblemDetail>, AppError> {
    let conn = state.pool.get()?;
    let detail = db::get_problem_by_id(&conn, id)?
        .ok_or_else(|| AppError::not_found("未找到该题目"))?;
    Ok(Json(detail))
}
