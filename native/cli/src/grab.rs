//! 视频站抓取：页面 URL → yt-dlp 解析直链 → 内嵌引擎下载。
//!
//! v1 范围：YouTube + Bilibili（yt-dlp 全站点支持，无需站点白名单）。
//! 不做：批量/播放列表/DRM（`--dump-json` 会失败并如实报错）。

use std::path::Path;

use fluxdown_cli::client::ClientError;
use fluxdown_cli::exit::ExitCode;

use crate::GrabArgs;

/// 视频页 URL → 直链（yt-dlp 解析）→ 交给内嵌引擎下载。
pub async fn run_grab(args: GrabArgs, json: bool, data_dir: &Path) -> Result<(), ClientError> {
    // 1) 解析 yt-dlp（托管路径 → 系统 PATH；手动路径需 DB，v1 从简）
    let managed = fluxdown_engine::components::managed_ytdlp_path(data_dir);
    let managed = if managed.is_file() {
        Some(managed)
    } else {
        // Windows 上 .bat 包装器（scoop/choco/pip 安装形态）也认
        let bat = managed.with_extension("bat");
        if bat.is_file() { Some(bat) } else { None }
    };
    let ytdlp = match managed {
        Some(p) => p,
        None => fluxdown_engine::components::find_system_ytdlp().ok_or_else(|| {
            ClientError::new(
                "yt-dlp not found: install it (managed install via app settings), or put yt-dlp(.exe/.bat) on PATH",
                ExitCode::Unknown,
            )
        })?,
    };

    // 2) yt-dlp --dump-json 拿元数据 + 直链（单视频，不做播放列表）
    let mut cmd = if ytdlp.extension().is_some_and(|e| e == "bat") {
        // Windows：.bat 包装器须经 cmd /C 启动
        let mut c = tokio::process::Command::new("cmd");
        c.arg("/C").arg(&ytdlp);
        c
    } else {
        tokio::process::Command::new(&ytdlp)
    };
    cmd.args([
        "--dump-json",
        "--no-playlist",
        "--no-warnings",
        "--format",
        if args.all_formats {
            "bestvideo*+bestaudio/best"
        } else {
            "best/bestvideo*+bestaudio"
        },
        &args.url,
    ]);
    let output = cmd
        .output()
        .await
        .map_err(|e| ClientError::new(format!("failed to run yt-dlp: {e}"), ExitCode::Unknown))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.lines().last().unwrap_or("unknown error");
        return Err(ClientError::new(
            format!("yt-dlp failed to resolve {}: {detail}", args.url),
            ExitCode::BadRequest,
        ));
    }

    // 3) 解析 JSON：取 url（直链）与 title（文件名）
    let text = String::from_utf8_lossy(&output.stdout);
    let info: serde_json::Value = text
        .lines()
        .last()
        .and_then(|line| serde_json::from_str(line).ok())
        .ok_or_else(|| ClientError::new("yt-dlp returned no JSON", ExitCode::Unknown))?;
    let direct_url = info
        .get("url")
        .and_then(|v| v.as_str())
        .or_else(|| {
            // 有格式组合时取 formats[].url 最后一个（最佳）
            info.get("formats")
                .and_then(|f| f.as_array())
                .and_then(|f| f.last())
                .and_then(|f| f.get("url"))
                .and_then(|v| v.as_str())
        })
        .ok_or_else(|| ClientError::new("no direct URL in yt-dlp output", ExitCode::Unknown))?;
    let title = info
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("video");

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "title": title,
                "url": direct_url,
                "ext": info.get("ext").and_then(|v| v.as_str()).unwrap_or(""),
            }))
            .unwrap_or_default()
        );
    } else {
        println!("resolved: {title}");
        println!("url: {direct_url}");
    }

    // 4) 用内嵌引擎下载（复用 add --local 流程）
    //    站点 CDN（B 站等）校验 Referer：把原页面 URL 作为 Referer 传入
    let add_args = crate::AddArgs {
        urls: vec![direct_url.to_string()],
        input_file: None,
        dir: args.dir.clone(),
        out: args.out.clone(),
        segments: None,
        proxy: None,
        user_agent: None,
        referrer: Some(args.url.clone()),
        cookies: None,
        queue: None,
        checksum: None,
        http_user: None,
        http_passwd: None,
        save_auth: false,
        pause: false,
        local: true,
    };
    crate::local::run_add_local(add_args, json, data_dir).await
}
