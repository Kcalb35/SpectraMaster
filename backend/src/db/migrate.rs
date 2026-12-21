use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use rusqlite::{params, Connection, OpenFlags};

use crate::db::{apply_pragmas, SCHEMA_SQL};
use crate::formula::Formula;

#[derive(Debug, Clone)]
pub struct MigrationReport {
    pub problems: usize,
    pub nmr: usize,
    pub mass: usize,
    pub both: usize,
    pub zero_formula: usize,
    pub problem_pics: usize,
    pub answer_pics: usize,
    pub copied_images: usize,
    pub unreferenced_images: usize,
}

pub fn migrate_from_legacy(
    legacy_db: &Path,
    legacy_images: &Path,
    data_dir: &Path,
    archive_unreferenced: Option<&Path>,
    force: bool,
) -> Result<MigrationReport, String> {
    if !legacy_db.is_file() {
        return Err(format!("旧数据库不存在: {}", legacy_db.display()));
    }
    if !legacy_images.is_dir() {
        return Err(format!("旧图片目录不存在: {}", legacy_images.display()));
    }

    let legacy = Connection::open_with_flags(legacy_db, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("无法打开旧数据库: {e}"))?;

    // Load legacy NMR rows, ensuring uniqueness per AnswerId.
    let mut nmr_map: HashMap<i64, Formula> = HashMap::new();
    {
        let mut stmt = legacy
            .prepare("SELECT AnswerId, C, H, O, N, F, Si, P, S, Cl, Br, I FROM NmrProblems")
            .map_err(|e| format!("读取 NmrProblems 失败: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    Formula {
                        c: row.get(1)?,
                        h: row.get(2)?,
                        o: row.get(3)?,
                        n: row.get(4)?,
                        f: row.get(5)?,
                        si: row.get(6)?,
                        p: row.get(7)?,
                        s: row.get(8)?,
                        cl: row.get(9)?,
                        br: row.get(10)?,
                        i: row.get(11)?,
                    },
                ))
            })
            .map_err(|e| format!("遍历 NmrProblems 失败: {e}"))?;
        for r in rows {
            let (aid, formula) = r.map_err(|e| format!("解析 NmrProblems 行失败: {e}"))?;
            if nmr_map.insert(aid, formula).is_some() {
                return Err(format!("发现重复的 NmrProblems.AnswerId: {aid}"));
            }
        }
    }

    // Load legacy Mass rows, ensuring uniqueness per AnswerId.
    let mut mass_map: HashMap<i64, f64> = HashMap::new();
    {
        let mut stmt = legacy
            .prepare("SELECT AnswerId, IonPeak FROM MassProblems")
            .map_err(|e| format!("读取 MassProblems 失败: {e}"))?;
        let rows = stmt
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, f64>(1)?)))
            .map_err(|e| format!("遍历 MassProblems 失败: {e}"))?;
        for r in rows {
            let (aid, peak) = r.map_err(|e| format!("解析 MassProblems 行失败: {e}"))?;
            if mass_map.insert(aid, peak).is_some() {
                return Err(format!("发现重复的 MassProblems.AnswerId: {aid}"));
            }
        }
    }

    // Load problem and answer pictures ordered by original Id.
    let mut prob_pics_map: HashMap<i64, Vec<String>> = HashMap::new();
    let mut problem_pics_count = 0usize;
    let mut referenced_files: HashSet<String> = HashSet::new();
    {
        let mut stmt = legacy
            .prepare("SELECT AnswerId, Path FROM ProblemPics ORDER BY Id ASC")
            .map_err(|e| format!("读取 ProblemPics 失败: {e}"))?;
        let rows = stmt
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)))
            .map_err(|e| format!("遍历 ProblemPics 失败: {e}"))?;
        for r in rows {
            let (aid, path) = r.map_err(|e| format!("解析 ProblemPics 行失败: {e}"))?;
            validate_filename(&path)?;
            if !legacy_images.join(&path).is_file() {
                return Err(format!("缺少题目图片文件: {path}"));
            }
            referenced_files.insert(path.clone());
            prob_pics_map.entry(aid).or_default().push(path);
            problem_pics_count += 1;
        }
    }

    let mut ans_pics_map: HashMap<i64, Vec<String>> = HashMap::new();
    let mut answer_pics_count = 0usize;
    {
        let mut stmt = legacy
            .prepare("SELECT AnswerId, Path FROM AnswerPics ORDER BY Id ASC")
            .map_err(|e| format!("读取 AnswerPics 失败: {e}"))?;
        let rows = stmt
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)))
            .map_err(|e| format!("遍历 AnswerPics 失败: {e}"))?;
        for r in rows {
            let (aid, path) = r.map_err(|e| format!("解析 AnswerPics 行失败: {e}"))?;
            validate_filename(&path)?;
            if !legacy_images.join(&path).is_file() {
                return Err(format!("缺少解析图片文件: {path}"));
            }
            referenced_files.insert(path.clone());
            ans_pics_map.entry(aid).or_default().push(path);
            answer_pics_count += 1;
        }
    }

    // Load all SpectraAnswers.
    let mut answers: Vec<(i64, String, String)> = Vec::new();
    {
        let mut stmt = legacy
            .prepare("SELECT Id, ProblemDescription, AnswerDescription FROM SpectraAnswers ORDER BY Id ASC")
            .map_err(|e| format!("读取 SpectraAnswers 失败: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                ))
            })
            .map_err(|e| format!("遍历 SpectraAnswers 失败: {e}"))?;
        for r in rows {
            answers.push(r.map_err(|e| format!("解析 SpectraAnswers 行失败: {e}"))?);
        }
    }

    // Prepare target directory and database.
    fs::create_dir_all(data_dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    let target_images_dir = data_dir.join("images");
    fs::create_dir_all(&target_images_dir).map_err(|e| format!("创建图片目录失败: {e}"))?;

    let target_db_path = data_dir.join("spectra.sqlite");
    let mut target =
        Connection::open(&target_db_path).map_err(|e| format!("打开目标数据库失败: {e}"))?;
    apply_pragmas(&target).map_err(|e| format!("设置 PRAGMA 失败: {e}"))?;
    target
        .execute_batch(SCHEMA_SQL)
        .map_err(|e| format!("初始化目标 Schema 失败: {e}"))?;

    let existing_count: i64 = target
        .query_row("SELECT COUNT(*) FROM problems", [], |row| row.get(0))
        .map_err(|e| format!("检查目标表失败: {e}"))?;
    if existing_count > 0 && !force {
        return Err(format!(
            "目标数据库已存在 {existing_count} 条记录，如需覆盖请加上 --force"
        ));
    }

    let mut report = MigrationReport {
        problems: 0,
        nmr: 0,
        mass: 0,
        both: 0,
        zero_formula: 0,
        problem_pics: problem_pics_count,
        answer_pics: answer_pics_count,
        copied_images: 0,
        unreferenced_images: 0,
    };

    let tx = target
        .transaction()
        .map_err(|e| format!("开启事务失败: {e}"))?;
    if force {
        tx.execute("DELETE FROM problem_images", [])
            .map_err(|e| format!("清空 problem_images 失败: {e}"))?;
        tx.execute("DELETE FROM problems", [])
            .map_err(|e| format!("清空 problems 失败: {e}"))?;
    }

    let mut max_id = 0i64;
    for (id, prob_desc, ans_desc) in &answers {
        let nmr = nmr_map.get(id).copied();
        let mass = mass_map.get(id).copied();
        let has_nmr = nmr.is_some();
        let has_mass = mass.is_some();
        let formula = nmr.unwrap_or_default();
        let formula_text = if has_nmr {
            formula.to_canonical_string()
        } else {
            String::new()
        };

        if has_nmr {
            report.nmr += 1;
            if formula.is_zero() {
                report.zero_formula += 1;
            }
        }
        if has_mass {
            report.mass += 1;
        }
        if has_nmr && has_mass {
            report.both += 1;
        }

        tx.execute(
            "INSERT INTO problems (
                id, has_nmr, has_mass, ion_peak,
                c, h, o, n, f, si, p, s, cl, br, i,
                formula_text, problem_desc, answer_desc
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                id,
                has_nmr as i64,
                has_mass as i64,
                mass,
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
                prob_desc,
                ans_desc,
            ],
        )
        .map_err(|e| format!("插入题目 {id} 失败: {e}"))?;

        if let Some(pics) = prob_pics_map.get(id) {
            for (idx, filename) in pics.iter().enumerate() {
                tx.execute(
                    "INSERT INTO problem_images (problem_id, kind, filename, sort_order) VALUES (?, 'problem', ?, ?)",
                    params![id, filename, idx as i64],
                )
                .map_err(|e| format!("插入题图失败: {e}"))?;
            }
        }
        if let Some(pics) = ans_pics_map.get(id) {
            for (idx, filename) in pics.iter().enumerate() {
                tx.execute(
                    "INSERT INTO problem_images (problem_id, kind, filename, sort_order) VALUES (?, 'answer', ?, ?)",
                    params![id, filename, idx as i64],
                )
                .map_err(|e| format!("插入答案图失败: {e}"))?;
            }
        }

        if *id > max_id {
            max_id = *id;
        }
        report.problems += 1;
    }

    // Keep AUTOINCREMENT sequence >= max migrated ID.
    let seq_updated = tx
        .execute(
            "UPDATE sqlite_sequence SET seq = ? WHERE name = 'problems'",
            [max_id],
        )
        .map_err(|e| format!("更新 sqlite_sequence 失败: {e}"))?;
    if seq_updated == 0 {
        tx.execute(
            "INSERT INTO sqlite_sequence (name, seq) VALUES ('problems', ?)",
            [max_id],
        )
        .map_err(|e| format!("写入 sqlite_sequence 失败: {e}"))?;
    }

    tx.commit().map_err(|e| format!("提交迁移事务失败: {e}"))?;

    // Copy referenced images.
    for filename in &referenced_files {
        let src = legacy_images.join(filename);
        let dst = target_images_dir.join(filename);
        fs::copy(&src, &dst).map_err(|e| format!("复制图片 {filename} 失败: {e}"))?;
        report.copied_images += 1;
    }

    // Count and optionally archive unreferenced files.
    if let Some(archive_dir) = archive_unreferenced {
        fs::create_dir_all(archive_dir).map_err(|e| format!("创建归档目录失败: {e}"))?;
    }
    for entry in fs::read_dir(legacy_images).map_err(|e| format!("扫描旧图片目录失败: {e}"))?
    {
        let entry = entry.map_err(|e| format!("读取目录项失败: {e}"))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !referenced_files.contains(&name) {
            report.unreferenced_images += 1;
            if let Some(archive_dir) = archive_unreferenced {
                fs::copy(&path, archive_dir.join(&name))
                    .map_err(|e| format!("归档未引用图片 {name} 失败: {e}"))?;
            }
        }
    }

    Ok(report)
}

fn validate_filename(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name == "."
        || name == ".."
        || name.contains('\0')
    {
        return Err(format!("非法图片文件名: {name}"));
    }
    Ok(())
}
