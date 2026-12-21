use std::path::Path as FsPath;

use axum::{
    extract::{Multipart, Path, State},
    Json,
};
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    auth::AdminUser,
    db::{self, ProblemDetail, ProblemInput},
    error::AppError,
    AppState,
};

#[derive(Debug, Serialize)]
pub struct UploadedFile {
    pub filename: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct UploadResponse {
    pub files: Vec<UploadedFile>,
}

fn detect_image_ext(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        Some("png")
    } else if bytes.len() >= 3 && bytes[..3] == [0xFF, 0xD8, 0xFF] {
        Some("jpg")
    } else if bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn validate_clean_filename(name: &str) -> Result<(), AppError> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name == "."
        || name == ".."
        || name.contains('\0')
    {
        return Err(AppError::bad_request(format!("非法图片文件名: {name}")));
    }
    Ok(())
}

fn validate_problem_input(images_dir: &FsPath, input: &ProblemInput) -> Result<(), AppError> {
    if !input.has_nmr && !input.has_mass {
        return Err(AppError::bad_request("请至少启用核磁或质谱属性之一"));
    }
    if input.problem_desc.trim().is_empty() {
        return Err(AppError::bad_request("请填写题目描述"));
    }
    if input.answer_desc.trim().is_empty() {
        return Err(AppError::bad_request("请填写题目解析"));
    }
    if input.has_nmr {
        if let Some(f) = input.formula {
            if !f.is_valid() {
                return Err(AppError::bad_request("分子式元素数量不能为负数"));
            }
        }
    }
    if input.has_mass {
        if let Some(peak) = input.ion_peak {
            if !peak.is_finite() || peak < 0.0 {
                return Err(AppError::bad_request("分子离子峰必须为非负数"));
            }
        } else {
            return Err(AppError::bad_request("启用质谱时请填写分子离子峰（无峰填 0）"));
        }
    }
    for name in input.problem_pics.iter().chain(input.answer_pics.iter()) {
        validate_clean_filename(name)?;
        if !images_dir.join(name).is_file() {
            return Err(AppError::bad_request(format!("图片文件不存在: {name}")));
        }
    }
    Ok(())
}

fn remove_files_best_effort(images_dir: &FsPath, files: Vec<String>) {
    for filename in files {
        if validate_clean_filename(&filename).is_err() {
            continue;
        }
        let path = images_dir.join(&filename);
        if path.is_file() {
            if let Err(err) = std::fs::remove_file(&path) {
                tracing::warn!(file = %filename, error = %err, "failed to remove unreferenced image");
            }
        }
    }
}

pub async fn upload_images(
    _user: AdminUser,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<UploadResponse>, AppError> {
    let images_dir = state.config.images_dir();
    tokio::fs::create_dir_all(&images_dir).await?;

    let max_bytes = state.config.max_upload_bytes;
    let mut uploaded = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::bad_request(format!("上传解析失败: {e}")))?
    {
        let data = field
            .bytes()
            .await
            .map_err(|e| AppError::bad_request(format!("读取上传文件失败: {e}")))?;
        if data.is_empty() {
            continue;
        }
        if data.len() > max_bytes {
            return Err(AppError::payload_too_large(format!(
                "单张图片超过限制（最大 {} MB）",
                max_bytes / (1024 * 1024)
            )));
        }
        let ext = detect_image_ext(&data)
            .ok_or_else(|| AppError::bad_request("仅支持 PNG、JPEG、WebP 或 GIF 图片格式"))?;

        let filename = format!("{}.{ext}", Uuid::new_v4());
        let dest = images_dir.join(&filename);
        tokio::fs::write(&dest, &data).await?;

        uploaded.push(UploadedFile {
            url: format!("/images/{filename}"),
            filename,
        });
    }

    if uploaded.is_empty() {
        return Err(AppError::bad_request("未检测到有效的上传图片"));
    }

    Ok(Json(UploadResponse { files: uploaded }))
}

pub async fn create_problem(
    _user: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<ProblemInput>,
) -> Result<Json<ProblemDetail>, AppError> {
    validate_problem_input(&state.config.images_dir(), &input)?;
    let mut conn = state.pool.get()?;
    let detail = db::create_problem(&mut conn, &input)?;
    Ok(Json(detail))
}

pub async fn update_problem(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<ProblemInput>,
) -> Result<Json<ProblemDetail>, AppError> {
    let images_dir = state.config.images_dir();
    validate_problem_input(&images_dir, &input)?;

    let mut conn = state.pool.get()?;
    let (detail, removed) = db::update_problem(&mut conn, id, &input)?
        .ok_or_else(|| AppError::not_found("未找到该题目"))?;
    drop(conn);

    remove_files_best_effort(&images_dir, removed);
    Ok(Json(detail))
}

pub async fn delete_problem(
    _user: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, AppError> {
    let images_dir = state.config.images_dir();
    let mut conn = state.pool.get()?;
    let removed = db::delete_problem(&mut conn, id)?
        .ok_or_else(|| AppError::not_found("未找到该题目"))?;
    drop(conn);

    let removed_count = removed.len();
    remove_files_best_effort(&images_dir, removed);
    Ok(Json(json!({ "deleted": true, "removed_images": removed_count })))
}
