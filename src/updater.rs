//! Тихое самообновление: при запуске игра сверяет свой файл с последним билдом
//! в GitHub Releases и при расхождении незаметно подменяет себя с перезапуском.
//!
//! Правила безопасности:
//! - нет интернета / таймаут / ошибка — игра просто запускается дальше;
//! - рядом с репозитарием (папка с `.git`) или при переменной окружения
//!   `NEON_FRONTIER_SKIP_UPDATE` обновление пропускается — чтобы разработка
//!   и CI-смок не «съели» сами себя;
//! - ETag/размер запоминаются до перезапуска — повторное обновление невозможно.

use bevy::prelude::*;
use std::path::{Path, PathBuf};

/// Репозиторий релизов: в CI подставляется `GITHUB_REPOSITORY`, иначе — основной.
#[cfg(windows)]
pub const RELEASE_REPO: &str = match option_env!("GITHUB_REPOSITORY") {
    Some(repo) => repo,
    None => "claude-agent-foxvuk/neon-frontier-rust",
};

/// Имя файла игры без расширения — из Cargo.toml через имя бинарника.
#[cfg(windows)]
pub const EXE_STEM: &str = env!("CARGO_BIN_NAME");

/// Переменная окружения, полностью отключающая самообновление.
#[cfg(windows)]
pub const SKIP_ENV_VAR: &str = "NEON_FRONTIER_SKIP_UPDATE";

pub const STATE_FILE_NAME: &str = "neon_frontier_update.txt";

/// Сведения об удалённом билде из HEAD-запроса.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RemoteBuild {
    pub size: Option<u64>,
    pub etag: Option<String>,
}

/// Прямая ссылка на единственный файл вечного релиза.
#[cfg(any(windows, test))]
pub fn download_url(repo: &str, exe_stem: &str) -> String {
    format!("https://github.com/{repo}/releases/latest/download/{exe_stem}.exe")
}

/// Нужно ли обновление.
///
/// Правило: если ETag известен и удалённо, и локально — решает он;
/// иначе сравниваются размеры (одинаковый размер означает тот же билд);
/// если данных нет вовсе — обновления нет.
#[cfg(any(windows, test))]
pub fn needs_update(remote: &RemoteBuild, local_size: u64, stored_etag: Option<&str>) -> bool {
    if let (Some(remote_etag), Some(stored)) = (&remote.etag, stored_etag) {
        return remote_etag != stored;
    }
    match remote.size {
        Some(size) => size != local_size,
        None => false,
    }
}

/// Пути временного и резервного файлов рядом с текущим исполняемым.
pub fn update_paths(exe: &Path) -> (PathBuf, PathBuf) {
    let mut downloaded = exe.to_path_buf();
    downloaded.set_extension("exe.new");
    let mut backup = exe.to_path_buf();
    backup.set_extension("exe.old");
    (downloaded, backup)
}

pub fn encode_state(remote: &RemoteBuild) -> String {
    let mut text = String::new();
    match &remote.etag {
        Some(etag) => text.push_str(&format!("etag = {etag}\n")),
        None => text.push_str("etag =\n"),
    }
    match remote.size {
        Some(size) => text.push_str(&format!("size = {size}\n")),
        None => text.push_str("size =\n"),
    }
    text
}

#[cfg(any(windows, test))]

pub fn decode_state(text: &str) -> RemoteBuild {
    let mut state = RemoteBuild::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "etag" if !value.is_empty() => state.etag = Some(value.to_string()),
            "size" if !value.is_empty() => state.size = value.parse().ok(),
            _ => {}
        }
    }
    state
}

/// Обновление выключено переменной окружения или запуском из клона репозитория.
#[cfg(any(windows, test))]
pub fn update_is_suppressed(env_skip: Option<&str>, dev_folder: bool) -> bool {
    env_skip.is_some_and(|value| !value.is_empty() && value != "0") || dev_folder
}

#[cfg(windows)]
fn probe_agent() -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_millis(2_500)))
            .build(),
    )
}

#[cfg(windows)]
fn download_agent() -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(600)))
            .build(),
    )
}

#[cfg(windows)]
fn probe_remote_build(agent: &ureq::Agent, url: &str) -> Option<RemoteBuild> {
    let response = agent.head(url).call().ok()?;
    if !response.status().is_success() {
        return None;
    }
    let headers = response.headers();
    let etag = headers
        .get("etag")
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let size = headers
        .get("content-length")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok());
    Some(RemoteBuild { size, etag })
}

#[cfg(windows)]
fn download_to(
    url: &str,
    dest: &Path,
    expected_size: Option<u64>,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Option<u64> {
    let mut response = download_agent().get(url).call().ok()?;
    if !response.status().is_success() {
        return None;
    }
    let total = expected_size.or(response.body().content_length());
    let mut reader = response.into_body().into_reader();
    let mut file = std::fs::File::create(dest).ok()?;
    let mut written = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        match std::io::Read::read(&mut reader, &mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                if std::io::Write::write_all(&mut file, &buffer[..count]).is_err() {
                    drop(file);
                    let _ = std::fs::remove_file(dest);
                    return None;
                }
                written += count as u64;
                progress(written, total);
            }
            Err(_) => {
                drop(file);
                // Обрыв скачивания: битый файл не должен остаться ни при каких
                // условиях — следующий запуск начнёт загрузку заново.
                let _ = std::fs::remove_file(dest);
                return None;
            }
        }
    }
    drop(file);
    // Нулевой или неполный файл — не обновление.
    if written == 0 {
        let _ = std::fs::remove_file(dest);
        return None;
    }
    if let Some(expected) = total {
        if written != expected {
            let _ = std::fs::remove_file(dest);
            return None;
        }
    }
    Some(written)
}

#[cfg(windows)]
fn load_state() -> RemoteBuild {
    std::fs::read_to_string(STATE_FILE_NAME)
        .map(|text| decode_state(&text))
        .unwrap_or_default()
}

fn save_state(remote: &RemoteBuild) {
    let _ = std::fs::write(STATE_FILE_NAME, encode_state(remote));
}

/// Точка входа: вызывается до создания окна, всегда безусловно. Может завершить
/// процесс при успешной подмене — тогда игра стартует уже новым билдом.
///
/// Ни одна ошибка и ни одна паника внутри не должна ронять игру: сеть, TLS и
/// файловые операции рассматриваются как «не получилось — запускаемся как есть».
#[cfg(windows)]
pub fn startup_update() {
    if let Err(_panic) =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(startup_update_inner))
    {
        // Паника в обновлении не должна ронять игру.
    }
}

#[cfg(windows)]
fn startup_update_inner() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let (downloaded, backup) = update_paths(&exe);
    // Подчистка прошлой подмены и битых частичных загрузок — всегда.
    let _ = std::fs::remove_file(&backup);
    let _ = std::fs::remove_file(&downloaded);
    let dev_folder = std::path::Path::new(".git").exists();
    if update_is_suppressed(std::env::var(SKIP_ENV_VAR).ok().as_deref(), dev_folder) {
        return;
    }

    let url = download_url(RELEASE_REPO, EXE_STEM);
    let remote = match probe_remote_build(&probe_agent(), &url) {
        Some(remote) => remote,
        None => return,
    };
    let local_size = std::fs::metadata(&exe).map(|meta| meta.len()).unwrap_or(0);
    let stored = load_state();
    if !needs_update(&remote, local_size, stored.etag.as_deref()) {
        // Запомнить метку, чтобы не перепроверять лишний раз в будущем.
        save_state(&remote);
        return;
    }

    println!("neon-update: found a newer build, downloading update...");
    let mut last_percent = -1_i32;
    let downloaded_size = download_to(&url, &downloaded, remote.size, |done, total| {
        if let Some(total) = total.filter(|total| *total > 0) {
            let percent = (done * 100 / total) as i32;
            if percent != last_percent {
                last_percent = percent;
                println!("neon-update: downloading update... {percent}%");
            }
        }
    });
    match downloaded_size {
        Some(_) => println!("neon-update: download complete, restarting..."),
        None => {
            let _ = std::fs::remove_file(&downloaded);
            return;
        }
    }
    if std::fs::rename(&exe, &backup).is_err() {
        let _ = std::fs::remove_file(&downloaded);
        return;
    }
    if std::fs::rename(&downloaded, &exe).is_err() {
        // Откат: вернуть старый файл на место и продолжить обычный запуск.
        let _ = std::fs::rename(&backup, &exe);
        return;
    }
    // Метка сохраняется ДО перезапуска — иначе новая игра снова обновится.
    save_state(&remote);
    if std::process::Command::new(&exe).spawn().is_ok() {
        std::process::exit(0);
    }
}

#[cfg(not(windows))]
pub fn startup_update() {}

// ── Фоновое обновление во время игры ──────────────────────────────────

/// Стадия фонового обновления.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum UpdateStage {
    #[default]
    Idle,
    Checking,
    Downloading,
    /// Файл обновления готов: игра перезапускается новым билдом.
    Ready,
}

#[derive(Default)]
struct SharedProgress {
    remote: Option<RemoteBuild>,
    needs_update: bool,
    downloaded: u64,
    total: Option<u64>,
    finished: bool,
    success: bool,
}

/// Состояние фонового обновления игры.
#[derive(Resource)]
pub struct UpdateFlow {
    pub stage: UpdateStage,
    next_check: f32,
    shared: std::sync::Arc<std::sync::Mutex<SharedProgress>>,
}

impl Default for UpdateFlow {
    fn default() -> Self {
        Self {
            stage: UpdateStage::Idle,
            // Первый фоновый взгляд — через полминуты после старта.
            next_check: 20.0,
            shared: std::sync::Arc::new(std::sync::Mutex::new(SharedProgress::default())),
        }
    }
}

impl UpdateFlow {
    /// Во время скачивания и перезапуска игровые горячие клавиши блокируются.
    pub fn blocks_input(&self) -> bool {
        matches!(self.stage, UpdateStage::Downloading | UpdateStage::Ready)
    }

    /// Доля загрузки для плашки на экране (0..=1), если известна.
    pub fn progress(&self) -> Option<f32> {
        let shared = self.shared.lock().ok()?;
        let total = shared.total?;
        if total == 0 {
            return None;
        }
        Some((shared.downloaded as f32 / total as f32).clamp(0.0, 1.0))
    }
}

const GAME_CHECK_INTERVAL: f32 = 600.0;

#[cfg(windows)]
fn spawn_background_update(shared: std::sync::Arc<std::sync::Mutex<SharedProgress>>) {
    std::thread::spawn(move || {
        let url = download_url(RELEASE_REPO, EXE_STEM);
        let fail = |shared: &std::sync::Arc<std::sync::Mutex<SharedProgress>>| {
            if let Ok(mut state) = shared.lock() {
                state.finished = true;
                state.success = false;
            }
        };
        let Ok(exe) = std::env::current_exe() else {
            fail(&shared);
            return;
        };
        let dev_folder = std::path::Path::new(".git").exists();
        if update_is_suppressed(std::env::var(SKIP_ENV_VAR).ok().as_deref(), dev_folder) {
            fail(&shared);
            return;
        }
        let (downloaded, _) = update_paths(&exe);
        let _ = std::fs::remove_file(&downloaded);
        let remote = match probe_remote_build(&probe_agent(), &url) {
            Some(remote) => remote,
            None => {
                fail(&shared);
                return;
            }
        };
        let local_size = std::fs::metadata(&exe).map(|meta| meta.len()).unwrap_or(0);
        let stored = load_state();
        if !needs_update(&remote, local_size, stored.etag.as_deref()) {
            fail(&shared);
            return;
        }
        if let Ok(mut state) = shared.lock() {
            state.remote = Some(remote.clone());
            state.needs_update = true;
        }
        let ok = download_to(&url, &downloaded, remote.size, |done, total| {
            if let Ok(mut state) = shared.lock() {
                state.downloaded = done;
                state.total = total;
            }
        })
        .is_some();
        if let Ok(mut state) = shared.lock() {
            state.finished = true;
            state.success = ok;
        }
    });
}

#[cfg(not(windows))]
fn spawn_background_update(_shared: std::sync::Arc<std::sync::Mutex<SharedProgress>>) {}

/// Тик фонового обновления: редкая проверка в отдельном потоке, никаких
/// блокировок кадра. Когда файл готов, стадия становится `Ready`.
pub fn tick_update_flow(time: Res<Time<Real>>, mut flow: ResMut<UpdateFlow>) {
    let dt = time.delta_secs().min(1.0);
    if flow.stage == UpdateStage::Ready {
        return;
    }
    let shared_handle = flow.shared.clone();
    if flow.stage == UpdateStage::Idle {
        flow.next_check -= dt;
        if flow.next_check <= 0.0 {
            flow.next_check = GAME_CHECK_INTERVAL;
            flow.stage = UpdateStage::Checking;
            spawn_background_update(shared_handle);
        }
        return;
    }
    let Ok(mut shared) = shared_handle.lock() else {
        return;
    };
    if shared.needs_update && flow.stage == UpdateStage::Checking {
        flow.stage = UpdateStage::Downloading;
    }
    if shared.finished {
        if shared.success {
            flow.stage = UpdateStage::Ready;
        } else {
            shared.finished = false;
            shared.needs_update = false;
            flow.stage = UpdateStage::Idle;
            flow.next_check = GAME_CHECK_INTERVAL;
        }
    }
}

/// Подменяет текущий файл скачанным и перезапускает игру. Вызывается только
/// из главного потока, когда стадия `Ready`.
pub fn install_and_restart(flow: &mut UpdateFlow) -> bool {
    let remote = {
        let Ok(shared) = flow.shared.lock() else {
            return false;
        };
        shared.remote.clone()
    };
    let Some(remote) = remote else {
        return false;
    };
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let (downloaded, backup) = update_paths(&exe);
    let _ = std::fs::remove_file(&backup);
    if std::fs::rename(&exe, &backup).is_err() {
        let _ = std::fs::remove_file(&downloaded);
        return false;
    }
    if std::fs::rename(&downloaded, &exe).is_err() {
        let _ = std::fs::rename(&backup, &exe);
        return false;
    }
    save_state(&remote);
    if std::process::Command::new(&exe).spawn().is_ok() {
        std::process::exit(0);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_url_targets_the_single_latest_release_asset() {
        assert_eq!(
            download_url("owner/repo", "neon-frontier"),
            "https://github.com/owner/repo/releases/latest/download/neon-frontier.exe"
        );
    }

    #[test]
    fn etag_comparison_takes_precedence_over_size() {
        let remote = RemoteBuild {
            size: Some(10),
            etag: Some("abc".to_string()),
        };
        assert!(!needs_update(&remote, 999, Some("abc")));
        assert!(needs_update(&remote, 10, Some("old")));
        // Метка ещё не запомнена — решает размер: равный размер = тот же файл.
        assert!(!needs_update(&remote, 10, None));
    }

    #[test]
    fn size_is_the_fallback_when_no_etag_is_known() {
        let remote = RemoteBuild {
            size: Some(10),
            etag: None,
        };
        assert!(needs_update(&remote, 11, None));
        assert!(!needs_update(&remote, 10, None));
        assert!(!needs_update(
            &remote,
            10,
            Some("stored-but-remote-has-none")
        ));
    }

    #[test]
    fn remote_without_any_metadata_never_triggers_an_update() {
        let remote = RemoteBuild::default();
        assert!(!needs_update(&remote, 123, None));
        assert!(!needs_update(&remote, 0, Some("abc")));
    }

    #[test]
    fn state_file_round_trips_etag_and_size() {
        let remote = RemoteBuild {
            size: Some(42),
            etag: Some("W/\"xyz\"".to_string()),
        };
        assert_eq!(decode_state(&encode_state(&remote)), remote);
        let empty = RemoteBuild::default();
        assert_eq!(decode_state(&encode_state(&empty)), empty);
        assert_eq!(decode_state("garbage"), RemoteBuild::default());
    }

    #[test]
    fn update_paths_sit_next_to_the_executable() {
        let (downloaded, backup) = update_paths(Path::new("C:/games/neon-frontier.exe"));
        assert!(downloaded.ends_with("neon-frontier.exe.new"));
        assert!(backup.ends_with("neon-frontier.exe.old"));
    }

    #[test]
    fn update_flow_blocks_hotkeys_only_while_downloading_or_restarting() {
        let mut flow = UpdateFlow::default();
        assert!(!flow.blocks_input());
        flow.stage = UpdateStage::Checking;
        assert!(!flow.blocks_input());
        flow.stage = UpdateStage::Downloading;
        assert!(flow.blocks_input());
        flow.stage = UpdateStage::Ready;
        assert!(flow.blocks_input());
    }

    #[test]
    fn background_progress_reports_download_fraction() {
        let flow = UpdateFlow::default();
        assert_eq!(flow.progress(), None);
        {
            let mut shared = flow.shared.lock().expect("state");
            shared.downloaded = 50;
            shared.total = Some(200);
        }
        assert_eq!(flow.progress(), Some(0.25));
    }

    #[test]
    fn dev_folders_and_env_opt_out_suppress_updates() {
        assert!(update_is_suppressed(Some("1"), false));
        assert!(update_is_suppressed(Some("true"), false));
        assert!(update_is_suppressed(None, true));
        assert!(update_is_suppressed(Some("0"), true));
        assert!(!update_is_suppressed(None, false));
        assert!(!update_is_suppressed(Some(""), false));
        assert!(!update_is_suppressed(Some("0"), false));
    }
}
