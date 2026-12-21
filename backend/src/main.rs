use std::path::PathBuf;

use spectra_master::{config::Config, db, routes, AppState};
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("spectra_master=info,tower_http=info")),
        )
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = args.first().map(String::as_str).unwrap_or("serve");

    match command {
        "serve" => {
            let config = Config::from_env();
            let rt = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(config.worker_threads)
                .enable_all()
                .build()
                .expect("failed to build tokio runtime");
            if let Err(err) = rt.block_on(run_serve(config)) {
                eprintln!("server error: {err}");
                std::process::exit(1);
            }
        }
        "migrate" => {
            if let Err(err) = run_migrate(&args[1..]) {
                eprintln!("migrate error: {err}");
                std::process::exit(1);
            }
        }
        "-h" | "--help" | "help" => {
            print_usage();
        }
        other => {
            eprintln!("unknown subcommand: {other}");
            print_usage();
            std::process::exit(2);
        }
    }
}

fn print_usage() {
    println!(
        "Usage:
  spectra-master [serve]
  spectra-master migrate --legacy-db <path> --legacy-images <dir> [--data-dir <dir>] [--archive-unreferenced <dir>] [--force]"
    );
}

fn run_migrate(args: &[String]) -> Result<(), String> {
    let mut legacy_db: Option<PathBuf> = None;
    let mut legacy_images: Option<PathBuf> = None;
    let mut data_dir = PathBuf::from("./data");
    let mut archive_unreferenced: Option<PathBuf> = None;
    let mut force = false;

    let mut idx = 0;
    while idx < args.len() {
        match args[idx].as_str() {
            "--legacy-db" => {
                idx += 1;
                let val = args.get(idx).ok_or("缺少 --legacy-db 参数值")?;
                legacy_db = Some(PathBuf::from(val));
            }
            "--legacy-images" => {
                idx += 1;
                let val = args.get(idx).ok_or("缺少 --legacy-images 参数值")?;
                legacy_images = Some(PathBuf::from(val));
            }
            "--data-dir" => {
                idx += 1;
                let val = args.get(idx).ok_or("缺少 --data-dir 参数值")?;
                data_dir = PathBuf::from(val);
            }
            "--archive-unreferenced" => {
                idx += 1;
                let val = args
                    .get(idx)
                    .ok_or("缺少 --archive-unreferenced 参数值")?;
                archive_unreferenced = Some(PathBuf::from(val));
            }
            "--force" => {
                force = true;
            }
            other => return Err(format!("未知参数: {other}")),
        }
        idx += 1;
    }

    let legacy_db = legacy_db.ok_or("请指定 --legacy-db <path>")?;
    let legacy_images = legacy_images.ok_or("请指定 --legacy-images <dir>")?;

    let report = db::migrate::migrate_from_legacy(
        &legacy_db,
        &legacy_images,
        &data_dir,
        archive_unreferenced.as_deref(),
        force,
    )?;

    println!("Migration complete:");
    println!("  problems:            {}", report.problems);
    println!("  nmr:                 {}", report.nmr);
    println!("  zero_formula_nmr:    {}", report.zero_formula);
    println!("  mass:                {}", report.mass);
    println!("  both (nmr & mass):   {}", report.both);
    println!("  problem_pics:        {}", report.problem_pics);
    println!("  answer_pics:         {}", report.answer_pics);
    println!("  copied_images:       {}", report.copied_images);
    println!("  unreferenced_images: {}", report.unreferenced_images);
    Ok(())
}

async fn run_serve(config: Config) -> Result<(), Box<dyn std::error::Error>> {
    tokio::fs::create_dir_all(config.images_dir()).await?;
    let pool = db::init_pool(&config.db_path()).map_err(|e| format!("{e:?}"))?;

    let bind_addr = config.bind_addr.clone();
    let state = AppState { config, pool };
    let app = routes::build_router(state);

    let listener = TcpListener::bind(&bind_addr).await?;
    info!(addr = %bind_addr, "SpectraMaster server listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("shutdown signal received");
}
