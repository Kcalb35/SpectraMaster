use std::fs;

use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use spectra_master::{config::Config, db, routes, AppState};
use tempfile::TempDir;
use tower::ServiceExt;

fn setup_test_app() -> (axum::Router, TempDir) {
    let dir = TempDir::new().unwrap();
    let data_dir = dir.path().join("data");
    let images_dir = data_dir.join("images");
    let static_dir = dir.path().join("static");
    fs::create_dir_all(&images_dir).unwrap();
    fs::create_dir_all(&static_dir).unwrap();
    fs::write(static_dir.join("index.html"), "<html><body>SPA</body></html>").unwrap();

    let pool = db::init_pool(&data_dir.join("spectra.sqlite")).unwrap();
    let config = Config {
        bind_addr: "127.0.0.1:0".to_string(),
        data_dir,
        static_dir,
        admin_username: "admin".to_string(),
        admin_password: Some("secret123".to_string()),
        jwt_secret: "test-jwt-secret-key-at-least-32-bytes".to_string(),
        jwt_ttl_hours: 24,
        max_upload_bytes: 2 * 1024 * 1024,
        cors_origin: None,
        worker_threads: 1,
    };

    let state = AppState { config, pool };
    (routes::build_router(state), dir)
}

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

async fn login_token(app: &axum::Router) -> String {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({ "username": "admin", "password": "secret123" }).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let data = body_json(resp).await;
    data["token"].as_str().unwrap().to_string()
}

fn minimal_png() -> Vec<u8> {
    vec![
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89,
    ]
}

fn build_multipart(field_name: &str, filename: &str, data: &[u8]) -> (String, Vec<u8>) {
    let boundary = "----SpectraTestBoundary12345";
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{field_name}\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

#[tokio::test]
async fn auth_and_crud_and_image_cleanup() {
    let (app, dir) = setup_test_app();
    let images_dir = dir.path().join("data/images");

    // Unauthorized access blocked.
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/api/auth/me").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // Wrong password rejected.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "username": "admin", "password": "wrong" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let token = login_token(&app).await;

    // Upload rejects non-image payload.
    let (ct, body) = build_multipart("file", "bad.png", b"not an image");
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/images")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, ct)
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // Upload valid PNGs.
    let png = minimal_png();
    let (ct1, body1) = build_multipart("file", "p1.png", &png);
    let resp1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/images")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, ct1)
                .body(Body::from(body1))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp1.status(), StatusCode::OK);
    let img1 = body_json(resp1).await["files"][0]["filename"]
        .as_str()
        .unwrap()
        .to_string();

    let (ct2, body2) = build_multipart("file", "p2.png", &png);
    let resp2 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/images")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, ct2)
                .body(Body::from(body2))
                .unwrap(),
        )
        .await
        .unwrap();
    let img2 = body_json(resp2).await["files"][0]["filename"]
        .as_str()
        .unwrap()
        .to_string();

    // Create NMR problem with formula C4H8O + mass peak 72.
    let create_req = json!({
        "has_nmr": true,
        "has_mass": true,
        "ion_peak": 72,
        "formula": { "c": 4, "h": 8, "o": 1 },
        "problem_desc": "氢谱与质谱如图",
        "answer_desc": "丁酮，基峰43",
        "problem_pics": [img1],
        "answer_pics": [img2]
    });
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/problems")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(create_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let created = body_json(resp).await;
    let id1 = created["id"].as_i64().unwrap();
    assert_eq!(created["formula_text"], "C4H8O");

    // Create zero-formula NMR problem sharing img1 to verify ref-counting.
    let create_zero = json!({
        "has_nmr": true,
        "has_mass": false,
        "ion_peak": null,
        "formula": { "c": 0, "h": 0, "o": 0 },
        "problem_desc": "无分子式谱图",
        "answer_desc": "综合解析",
        "problem_pics": [img1],
        "answer_pics": []
    });
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/admin/problems")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(create_zero.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let id2 = body_json(resp).await["id"].as_i64().unwrap();

    // Stats check.
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/api/stats").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let stats = body_json(resp).await;
    assert_eq!(stats, json!({ "total": 2, "nmr": 2, "mass": 1, "both": 1 }));

    // Search by formula (lowercase), 1-char CJK keyword, peak range, zero formula.
    let f_res = body_json(
        app.clone()
            .oneshot(
                Request::builder()
                    .uri("/api/problems?formula=c4h8o")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(f_res["total"], 1);
    assert_eq!(f_res["items"][0]["id"], id1);

    let cjk_uri = format!("/api/problems?q=%E9%85%AE"); // "酮"
    let cjk_res = body_json(
        app.clone()
            .oneshot(Request::builder().uri(cjk_uri).body(Body::empty()).unwrap())
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(cjk_res["total"], 1);

    let zero_res = body_json(
        app.clone()
            .oneshot(
                Request::builder()
                    .uri("/api/problems?no_formula=true")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(zero_res["total"], 1);
    assert_eq!(zero_res["items"][0]["id"], id2);

    // Delete id1: img2 is unreferenced (removed from disk), img1 is still used by id2 (kept).
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri(format!("/api/admin/problems/{id1}"))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(images_dir.join(&img1).is_file());
    assert!(!images_dir.join(&img2).is_file());

    // Delete id2: now img1 is unreferenced and removed from disk.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri(format!("/api/admin/problems/{id2}"))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(!images_dir.join(&img1).is_file());
}

#[tokio::test]
async fn special_char_images_and_spa_fallback_and_api_404() {
    let (app, dir) = setup_test_app();
    let special_name = "test_C6H12O&C5H12O碳谱 .png";
    fs::write(dir.path().join("data/images").join(special_name), minimal_png()).unwrap();

    let encoded_uri =
        "/images/test_C6H12O%26C5H12O%E7%A2%B3%E8%B0%B1%20.png";
    let resp = app
        .clone()
        .oneshot(Request::builder().uri(encoded_uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers().get(header::CACHE_CONTROL).unwrap(),
        "public, max-age=31536000, immutable"
    );

    // Unknown API returns JSON 404, not index.html.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/does-not-exist")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let data = body_json(resp).await;
    assert_eq!(data["error"], "not found");

    // Legacy frontend route falls back to SPA index.html.
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/answer/1").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = String::from_utf8(
        resp.into_body().collect().await.unwrap().to_bytes().to_vec(),
    )
    .unwrap();
    assert!(body.contains("SPA"));
}

#[test]
fn legacy_migration_preserves_ids_and_archives_orphans() {
    let tmp = TempDir::new().unwrap();
    let legacy_db = tmp.path().join("legacy.sqlite");
    let legacy_imgs = tmp.path().join("legacy_imgs");
    let data_dir = tmp.path().join("new_data");
    let archive_dir = tmp.path().join("archive");
    fs::create_dir_all(&legacy_imgs).unwrap();
    fs::write(legacy_imgs.join("used_p.png"), minimal_png()).unwrap();
    fs::write(legacy_imgs.join("used_a.png"), minimal_png()).unwrap();
    fs::write(legacy_imgs.join("orphan.png"), minimal_png()).unwrap();

    let conn = Connection::open(&legacy_db).unwrap();
    conn.execute_batch(
        "CREATE TABLE SpectraAnswers (Id int NOT NULL, ProblemDescription TEXT, AnswerDescription TEXT);
         CREATE TABLE NmrProblems (Id int NOT NULL, H int NOT NULL, C int NOT NULL, N int NOT NULL, O int NOT NULL, F int NOT NULL, Si int NOT NULL, P int NOT NULL, S int NOT NULL, Cl int NOT NULL, Br int NOT NULL, I int NOT NULL, AnswerId int NOT NULL);
         CREATE TABLE MassProblems (Id int NOT NULL, IonPeak float NOT NULL, AnswerId int NOT NULL);
         CREATE TABLE ProblemPics (Id int NOT NULL, Path TEXT, AnswerId int NOT NULL);
         CREATE TABLE AnswerPics (Id int NOT NULL, Path TEXT, AnswerId int NOT NULL);",
    )
    .unwrap();
    conn.execute(
        "INSERT INTO SpectraAnswers VALUES (5, 'p5', 'a5')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO SpectraAnswers VALUES (10, 'p10', 'a10')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO NmrProblems VALUES (1, 0,0,0,0,0,0,0,0,0,0,0, 5)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO MassProblems VALUES (1, 72.0, 5)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO NmrProblems VALUES (2, 14,7,0,1,0,0,0,0,0,0,0, 10)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ProblemPics VALUES (1, 'used_p.png', 5)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO AnswerPics VALUES (1, 'used_a.png', 10)",
        [],
    )
    .unwrap();
    drop(conn);

    let report = db::migrate::migrate_from_legacy(
        &legacy_db,
        &legacy_imgs,
        &data_dir,
        Some(&archive_dir),
        false,
    )
    .unwrap();

    assert_eq!(report.problems, 2);
    assert_eq!(report.nmr, 2);
    assert_eq!(report.zero_formula, 1);
    assert_eq!(report.mass, 1);
    assert_eq!(report.both, 1);
    assert_eq!(report.copied_images, 2);
    assert_eq!(report.unreferenced_images, 1);
    assert!(data_dir.join("images/used_p.png").is_file());
    assert!(data_dir.join("images/used_a.png").is_file());
    assert!(!data_dir.join("images/orphan.png").is_file());
    assert!(archive_dir.join("orphan.png").is_file());

    // Confirm sqlite_sequence >= 10 so next insert gets id 11.
    let pool = db::init_pool(&data_dir.join("spectra.sqlite")).unwrap();
    let mut new_conn = pool.get().unwrap();
    let created = db::create_problem(
        &mut new_conn,
        &db::ProblemInput {
            has_nmr: false,
            has_mass: true,
            ion_peak: Some(100.0),
            formula: None,
            problem_desc: "new".to_string(),
            answer_desc: "ans".to_string(),
            problem_pics: vec![],
            answer_pics: vec![],
        },
    )
    .unwrap();
    assert_eq!(created.id, 11);

    let stats = db::get_stats(&new_conn).unwrap();
    assert_eq!(stats.total, 3);
    assert_eq!(params![1].len(), 1);
}
