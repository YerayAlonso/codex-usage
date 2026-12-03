use crate::{app::AppState, i18n};
use serde_json::json;
use std::{sync::Arc, time::Duration};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::UpdaterExt;
use tokio::{sync::Mutex, time::sleep};

const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
const RETRY_INTERVAL: Duration = Duration::from_secs(60 * 60);
const BUSY_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Updates(Mutex<()>);

pub fn enabled(app: &AppHandle) -> bool {
    #[cfg(target_os = "linux")]
    if app.env().appimage.is_none() {
        return false;
    }
    !cfg!(debug_assertions) && app.config().plugins.0.contains_key("updater")
}

#[tauri::command]
pub fn updates_enabled(app: AppHandle) -> bool {
    enabled(&app)
}

#[tauri::command]
pub async fn check_for_updates(
    app: AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
) -> Result<(), String> {
    if !enabled(&app) {
        return Err("@error.updateUnavailable".into());
    }
    check(&app, &state, false).await.map(|_| ())
}

pub async fn schedule(app: AppHandle, state: Arc<AppState>) {
    sleep(Duration::from_secs(30)).await;
    loop {
        let delay = match check(&app, &state, true).await {
            Ok(true) => CHECK_INTERVAL,
            Ok(false) => BUSY_INTERVAL,
            Err(_) => RETRY_INTERVAL,
        };
        sleep(delay).await;
    }
}

// false means the app was in use and the automatic check should try again soon.
async fn check(app: &AppHandle, state: &AppState, background: bool) -> Result<bool, String> {
    let updates = app.state::<Updates>();
    let Ok(_check) = updates.0.try_lock() else {
        return if background {
            Ok(false)
        } else {
            Err("@error.updateBusy".into())
        };
    };
    if background && app.get_webview_window("panel").is_some() {
        return Ok(false);
    }
    match check_and_install(app, state, background).await {
        Err(error) if error != "@error.busy" => {
            state.log("error", &error);
            state.publish(app);
            Err(error)
        }
        result => result,
    }
}

async fn check_and_install(
    app: &AppHandle,
    state: &AppState,
    background: bool,
) -> Result<bool, String> {
    let update_error = |error| i18n::detail("error.update", error);
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(update_error)?;
    let Some(mut update) = updater.check().await.map_err(update_error)? else {
        return Ok(true);
    };
    update.timeout = Some(Duration::from_secs(180));
    let bytes = update
        .download(|_, _| {}, || {})
        .await
        .map_err(update_error)?;

    // Keep quota operations and state saves from running while the installer takes over.
    let _operation = match state.try_operation() {
        Err(_) if background => return Ok(false),
        result => result?,
    };
    if background && app.get_webview_window("panel").is_some() {
        return Ok(false);
    }
    state.log(
        "info",
        &i18n::msg("log.updateInstall", json!({"version": update.version})),
    );
    update.install(bytes).map_err(update_error)?;
    // On Windows Tauri hands over to NSIS, which relaunches the installed app.
    app.restart();
}
