pub mod migrate;

use std::collections::HashMap;
use std::path::Path;

use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, params_from_iter, types::Value, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::formula::Formula;

pub type DbPool = Pool<SqliteConnectionManager>;

const SCHEMA_SQL: &str = include_str!("schema.sql");

#[derive(Debug)]
struct LowMemCustomizer;

impl r2d2::CustomizeConnection<Connection, rusqlite::Error> for LowMemCustomizer {
    fn on_acquire(&self, conn: &mut Connection) -> Result<(), rusqlite::Error> {
        apply_pragmas(conn)
    }
}

pub fn apply_pragmas(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA cache_size = -2000;
         PRAGMA temp_store = MEMORY;
         PRAGMA mmap_size = 0;",
    )
}

pub fn init_pool(db_path: &Path) -> Result<DbPool, AppError> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let manager = SqliteConnectionManager::file(db_path);
    let pool = Pool::builder()
        .max_size(4)
        .connection_customizer(Box::new(LowMemCustomizer))
        .build(manager)?;

    let conn = pool.get()?;
    conn.execute_batch(SCHEMA_SQL)?;
    Ok(pool)
}

#[derive(Clone, Debug, Serialize)]
pub struct Stats {
    pub total: i64,
    pub nmr: i64,
    pub mass: i64,
    pub both: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProblemSummary {
    pub id: i64,
    pub has_nmr: bool,
    pub has_mass: bool,
    pub ion_peak: Option<f64>,
    pub formula: Option<Formula>,
    pub formula_text: String,
    pub problem_desc: String,
    pub problem_pics: Vec<String>,
    pub answer_pic_count: usize,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProblemDetail {
    pub id: i64,
    pub has_nmr: bool,
    pub has_mass: bool,
    pub ion_peak: Option<f64>,
    pub formula: Option<Formula>,
    pub formula_text: String,
    pub problem_desc: String,
    pub answer_desc: String,
    pub problem_pics: Vec<String>,
    pub answer_pics: Vec<String>,
    pub prev_id: Option<i64>,
    pub next_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProblemListResponse {
    pub items: Vec<ProblemSummary>,
    pub total: i64,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProblemKind {
    #[default]
    All,
    Nmr,
    Mass,
    Both,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    #[default]
    IdAsc,
    IdDesc,
    CarbonAsc,
    PeakAsc,
}

#[derive(Clone, Debug, Default)]
pub struct ProblemFilter {
    pub kind: ProblemKind,
    pub no_formula: bool,
    pub formula: Option<Formula>,
    pub no_peak: bool,
    pub peak_min: Option<f64>,
    pub peak_max: Option<f64>,
    pub q: Option<String>,
    pub sort: SortOrder,
    pub page: u32,
    pub page_size: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProblemInput {
    pub has_nmr: bool,
    pub has_mass: bool,
    pub ion_peak: Option<f64>,
    pub formula: Option<Formula>,
    pub problem_desc: String,
    pub answer_desc: String,
    #[serde(default)]
    pub problem_pics: Vec<String>,
    #[serde(default)]
    pub answer_pics: Vec<String>,
}

pub fn get_stats(conn: &Connection) -> Result<Stats, AppError> {
    let stats = conn.query_row(
        "SELECT
            COUNT(*),
            COALESCE(SUM(CASE WHEN has_nmr = 1 THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN has_mass = 1 THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN has_nmr = 1 AND has_mass = 1 THEN 1 ELSE 0 END), 0)
         FROM problems",
        [],
        |row| {
            Ok(Stats {
                total: row.get(0)?,
                nmr: row.get(1)?,
                mass: row.get(2)?,
                both: row.get(3)?,
            })
        },
    )?;
    Ok(stats)
}

fn escape_like(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' | '%' | '_' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

pub fn list_problems(
    conn: &Connection,
    filter: &ProblemFilter,
) -> Result<ProblemListResponse, AppError> {
    let page = filter.page.max(1);
    let page_size = filter.page_size.clamp(1, 100);
    let offset = (page as i64 - 1) * page_size as i64;

    let mut clauses: Vec<String> = Vec::new();
    let mut params: Vec<Value> = Vec::new();

    match filter.kind {
        ProblemKind::All => {}
        ProblemKind::Nmr => clauses.push("has_nmr = 1".to_string()),
        ProblemKind::Mass => clauses.push("has_mass = 1".to_string()),
        ProblemKind::Both => clauses.push("has_nmr = 1 AND has_mass = 1".to_string()),
    }

    if filter.no_formula {
        clauses.push(
            "has_nmr = 1 AND c = 0 AND h = 0 AND o = 0 AND n = 0 AND f = 0 AND si = 0 AND p = 0 AND s = 0 AND cl = 0 AND br = 0 AND i = 0"
                .to_string(),
        );
    } else if let Some(f) = filter.formula {
        clauses.push(
            "has_nmr = 1 AND c = ? AND h = ? AND o = ? AND n = ? AND f = ? AND si = ? AND p = ? AND s = ? AND cl = ? AND br = ? AND i = ?"
                .to_string(),
        );
        for v in [f.c, f.h, f.o, f.n, f.f, f.si, f.p, f.s, f.cl, f.br, f.i] {
            params.push(Value::Integer(v as i64));
        }
    }

    if filter.no_peak {
        clauses.push("has_mass = 1 AND ion_peak = 0".to_string());
    } else {
        if let Some(min_p) = filter.peak_min {
            clauses.push("has_mass = 1 AND ion_peak >= ?".to_string());
            params.push(Value::Real(min_p));
        }
        if let Some(max_p) = filter.peak_max {
            clauses.push("has_mass = 1 AND ion_peak <= ?".to_string());
            params.push(Value::Real(max_p));
        }
    }

    if let Some(q) = filter.q.as_deref() {
        for raw_term in q.split_whitespace() {
            let term = raw_term.trim();
            if term.is_empty() {
                continue;
            }
            let pattern = format!("%{}%", escape_like(term));
            let maybe_id = term
                .strip_prefix('#')
                .unwrap_or(term)
                .parse::<i64>()
                .ok()
                .filter(|&v| v > 0);

            if let Some(id_val) = maybe_id {
                clauses.push(
                    "(id = ? OR formula_text LIKE ? ESCAPE '\\' COLLATE NOCASE OR problem_desc LIKE ? ESCAPE '\\' COLLATE NOCASE OR answer_desc LIKE ? ESCAPE '\\' COLLATE NOCASE)"
                        .to_string(),
                );
                params.push(Value::Integer(id_val));
                params.push(Value::Text(pattern.clone()));
                params.push(Value::Text(pattern.clone()));
                params.push(Value::Text(pattern));
            } else {
                clauses.push(
                    "(formula_text LIKE ? ESCAPE '\\' COLLATE NOCASE OR problem_desc LIKE ? ESCAPE '\\' COLLATE NOCASE OR answer_desc LIKE ? ESCAPE '\\' COLLATE NOCASE)"
                        .to_string(),
                );
                params.push(Value::Text(pattern.clone()));
                params.push(Value::Text(pattern.clone()));
                params.push(Value::Text(pattern));
            }
        }
    }

    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", clauses.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) FROM problems {where_sql}");
    let total: i64 = conn.query_row(&count_sql, params_from_iter(params.iter()), |row| {
        row.get(0)
    })?;

    let order_sql = match filter.sort {
        SortOrder::IdAsc => "ORDER BY id ASC",
        SortOrder::IdDesc => "ORDER BY id DESC",
        SortOrder::CarbonAsc => {
            "ORDER BY CASE WHEN has_nmr = 1 AND c > 0 THEN 0 WHEN has_nmr = 1 THEN 1 ELSE 2 END, c ASC, h ASC, id ASC"
        }
        SortOrder::PeakAsc => "ORDER BY CASE WHEN has_mass = 1 AND ion_peak IS NOT NULL THEN 0 ELSE 1 END, ion_peak ASC, id ASC",
    };

    let query_sql = format!(
        "SELECT id, has_nmr, has_mass, ion_peak, c, h, o, n, f, si, p, s, cl, br, i,
                formula_text, problem_desc, updated_at
         FROM problems
         {where_sql}
         {order_sql}
         LIMIT ? OFFSET ?"
    );
    let mut query_params = params;
    query_params.push(Value::Integer(page_size as i64));
    query_params.push(Value::Integer(offset));

    let mut stmt = conn.prepare(&query_sql)?;
    let mut items = stmt
        .query_map(params_from_iter(query_params.iter()), |row| {
            let has_nmr: i64 = row.get(1)?;
            let has_mass: i64 = row.get(2)?;
            let ion_peak: Option<f64> = row.get(3)?;
            let formula = if has_nmr != 0 {
                Some(Formula {
                    c: row.get(4)?,
                    h: row.get(5)?,
                    o: row.get(6)?,
                    n: row.get(7)?,
                    f: row.get(8)?,
                    si: row.get(9)?,
                    p: row.get(10)?,
                    s: row.get(11)?,
                    cl: row.get(12)?,
                    br: row.get(13)?,
                    i: row.get(14)?,
                })
            } else {
                None
            };
            Ok(ProblemSummary {
                id: row.get(0)?,
                has_nmr: has_nmr != 0,
                has_mass: has_mass != 0,
                ion_peak: if has_mass != 0 { ion_peak } else { None },
                formula,
                formula_text: row.get(15)?,
                problem_desc: row.get(16)?,
                problem_pics: Vec::new(),
                answer_pic_count: 0,
                updated_at: row.get(17)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    if !items.is_empty() {
        let ids: Vec<i64> = items.iter().map(|it| it.id).collect();
        let placeholders = vec!["?"; ids.len()].join(",");
        let img_sql = format!(
            "SELECT problem_id, kind, filename
             FROM problem_images
             WHERE problem_id IN ({placeholders})
             ORDER BY problem_id ASC, kind ASC, sort_order ASC, id ASC"
        );
        let mut img_stmt = conn.prepare(&img_sql)?;
        let id_params: Vec<Value> = ids.into_iter().map(Value::Integer).collect();
        let mut prob_pics_map: HashMap<i64, Vec<String>> = HashMap::new();
        let mut ans_count_map: HashMap<i64, usize> = HashMap::new();

        let rows = img_stmt.query_map(params_from_iter(id_params.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for r in rows {
            let (pid, kind, filename) = r?;
            if kind == "problem" {
                prob_pics_map.entry(pid).or_default().push(filename);
            } else {
                *ans_count_map.entry(pid).or_insert(0) += 1;
            }
        }
        for item in &mut items {
            if let Some(pics) = prob_pics_map.remove(&item.id) {
                item.problem_pics = pics;
            }
            if let Some(cnt) = ans_count_map.remove(&item.id) {
                item.answer_pic_count = cnt;
            }
        }
    }

    Ok(ProblemListResponse {
        items,
        total,
        page,
        page_size,
    })
}

pub fn get_problem_by_id(conn: &Connection, id: i64) -> Result<Option<ProblemDetail>, AppError> {
    let base = conn
        .query_row(
            "SELECT id, has_nmr, has_mass, ion_peak, c, h, o, n, f, si, p, s, cl, br, i,
                    formula_text, problem_desc, answer_desc, created_at, updated_at
             FROM problems
             WHERE id = ?",
            [id],
            |row| {
                let has_nmr: i64 = row.get(1)?;
                let has_mass: i64 = row.get(2)?;
                let ion_peak: Option<f64> = row.get(3)?;
                let formula = if has_nmr != 0 {
                    Some(Formula {
                        c: row.get(4)?,
                        h: row.get(5)?,
                        o: row.get(6)?,
                        n: row.get(7)?,
                        f: row.get(8)?,
                        si: row.get(9)?,
                        p: row.get(10)?,
                        s: row.get(11)?,
                        cl: row.get(12)?,
                        br: row.get(13)?,
                        i: row.get(14)?,
                    })
                } else {
                    None
                };
                Ok(ProblemDetail {
                    id: row.get(0)?,
                    has_nmr: has_nmr != 0,
                    has_mass: has_mass != 0,
                    ion_peak: if has_mass != 0 { ion_peak } else { None },
                    formula,
                    formula_text: row.get(15)?,
                    problem_desc: row.get(16)?,
                    answer_desc: row.get(17)?,
                    problem_pics: Vec::new(),
                    answer_pics: Vec::new(),
                    prev_id: None,
                    next_id: None,
                    created_at: row.get(18)?,
                    updated_at: row.get(19)?,
                })
            },
        )
        .optional()?;

    let Some(mut detail) = base else {
        return Ok(None);
    };

    let mut stmt = conn.prepare(
        "SELECT kind, filename FROM problem_images
         WHERE problem_id = ?
         ORDER BY kind ASC, sort_order ASC, id ASC",
    )?;
    let img_rows = stmt.query_map([id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for r in img_rows {
        let (kind, filename) = r?;
        if kind == "problem" {
            detail.problem_pics.push(filename);
        } else {
            detail.answer_pics.push(filename);
        }
    }

    detail.prev_id = conn
        .query_row("SELECT MAX(id) FROM problems WHERE id < ?", [id], |row| {
            row.get(0)
        })
        .optional()?
        .flatten();
    detail.next_id = conn
        .query_row("SELECT MIN(id) FROM problems WHERE id > ?", [id], |row| {
            row.get(0)
        })
        .optional()?
        .flatten();

    Ok(Some(detail))
}

pub fn create_problem(conn: &mut Connection, input: &ProblemInput) -> Result<ProblemDetail, AppError> {
    let formula = if input.has_nmr {
        input.formula.unwrap_or_default()
    } else {
        Formula::default()
    };
    let formula_text = if input.has_nmr {
        formula.to_canonical_string()
    } else {
        String::new()
    };
    let ion_peak = if input.has_mass {
        input.ion_peak
    } else {
        None
    };

    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO problems (
            has_nmr, has_mass, ion_peak,
            c, h, o, n, f, si, p, s, cl, br, i,
            formula_text, problem_desc, answer_desc
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            input.has_nmr as i64,
            input.has_mass as i64,
            ion_peak,
            formula.c,
            formula.h,
            formula.o,
            formula.n,
            formula.f,
            formula.si,
            formula.p,
            formula.s,
            formula.cl,
            formula.br,
            formula.i,
            formula_text,
            input.problem_desc.trim(),
            input.answer_desc.trim(),
        ],
    )?;
    let id = tx.last_insert_rowid();

    insert_images(&tx, id, "problem", &input.problem_pics)?;
    insert_images(&tx, id, "answer", &input.answer_pics)?;
    tx.commit()?;

    get_problem_by_id(conn, id)?
        .ok_or_else(|| AppError::internal("created problem could not be reloaded"))
}

pub fn update_problem(
    conn: &mut Connection,
    id: i64,
    input: &ProblemInput,
) -> Result<Option<(ProblemDetail, Vec<String>)>, AppError> {
    let formula = if input.has_nmr {
        input.formula.unwrap_or_default()
    } else {
        Formula::default()
    };
    let formula_text = if input.has_nmr {
        formula.to_canonical_string()
    } else {
        String::new()
    };
    let ion_peak = if input.has_mass {
        input.ion_peak
    } else {
        None
    };

    let tx = conn.transaction()?;
    let exists: Option<i64> = tx
        .query_row("SELECT id FROM problems WHERE id = ?", [id], |row| row.get(0))
        .optional()?;
    if exists.is_none() {
        return Ok(None);
    }

    let old_files = collect_problem_images(&tx, id)?;

    tx.execute(
        "UPDATE problems SET
            has_nmr = ?, has_mass = ?, ion_peak = ?,
            c = ?, h = ?, o = ?, n = ?, f = ?, si = ?, p = ?, s = ?, cl = ?, br = ?, i = ?,
            formula_text = ?, problem_desc = ?, answer_desc = ?,
            updated_at = datetime('now')
         WHERE id = ?",
        params![
            input.has_nmr as i64,
            input.has_mass as i64,
            ion_peak,
            formula.c,
            formula.h,
            formula.o,
            formula.n,
            formula.f,
            formula.si,
            formula.p,
            formula.s,
            formula.cl,
            formula.br,
            formula.i,
            formula_text,
            input.problem_desc.trim(),
            input.answer_desc.trim(),
            id,
        ],
    )?;

    tx.execute("DELETE FROM problem_images WHERE problem_id = ?", [id])?;
    insert_images(&tx, id, "problem", &input.problem_pics)?;
    insert_images(&tx, id, "answer", &input.answer_pics)?;

    let unreferenced = find_unreferenced(&tx, old_files)?;
    tx.commit()?;

    let detail = get_problem_by_id(conn, id)?
        .ok_or_else(|| AppError::internal("updated problem could not be reloaded"))?;
    Ok(Some((detail, unreferenced)))
}

pub fn delete_problem(conn: &mut Connection, id: i64) -> Result<Option<Vec<String>>, AppError> {
    let tx = conn.transaction()?;
    let exists: Option<i64> = tx
        .query_row("SELECT id FROM problems WHERE id = ?", [id], |row| row.get(0))
        .optional()?;
    if exists.is_none() {
        return Ok(None);
    }

    let old_files = collect_problem_images(&tx, id)?;
    tx.execute("DELETE FROM problems WHERE id = ?", [id])?;
    let unreferenced = find_unreferenced(&tx, old_files)?;
    tx.commit()?;
    Ok(Some(unreferenced))
}

fn insert_images(
    conn: &Connection,
    problem_id: i64,
    kind: &str,
    files: &[String],
) -> Result<(), AppError> {
    let mut stmt = conn.prepare(
        "INSERT INTO problem_images (problem_id, kind, filename, sort_order) VALUES (?, ?, ?, ?)",
    )?;
    for (idx, filename) in files.iter().enumerate() {
        stmt.execute(params![problem_id, kind, filename, idx as i64])?;
    }
    Ok(())
}

fn collect_problem_images(conn: &Connection, problem_id: i64) -> Result<Vec<String>, AppError> {
    let mut stmt = conn.prepare("SELECT DISTINCT filename FROM problem_images WHERE problem_id = ?")?;
    let rows = stmt
        .query_map([problem_id], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn find_unreferenced(conn: &Connection, candidates: Vec<String>) -> Result<Vec<String>, AppError> {
    let mut unref = Vec::new();
    let mut stmt = conn.prepare("SELECT COUNT(*) FROM problem_images WHERE filename = ?")?;
    for filename in candidates {
        let count: i64 = stmt.query_row([&filename], |row| row.get(0))?;
        if count == 0 {
            unref.push(filename);
        }
    }
    Ok(unref)
}
