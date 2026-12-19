// SPDX-License-Identifier: GPL-3.0-only

//! Default web browser through `xdg-settings`, which every desktop-file-based Linux session reads.

use std::env;
use std::path::PathBuf;
use std::process::Command;

/// The desktop entry that Elaris installs. It must match `bridge/src/external_url_handler_linux.cpp`.
const DESKTOP_ID: &str = "org.elarisbrowser.Elaris.desktop";

/// An absolute directory from `name`, or `None` when it is unset, empty or relative (the XDG base
/// directory specification says to ignore the last two).
fn xdg_dir(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

/// The `applications` directories the desktop searches for `DESKTOP_ID`, in XDG order.
fn applications_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    match xdg_dir("XDG_DATA_HOME") {
        Some(data_home) => dirs.push(data_home),
        None => {
            if let Some(home) = xdg_dir("HOME") {
                dirs.push(home.join(".local/share"));
            }
        }
    }
    match env::var_os("XDG_DATA_DIRS").filter(|value| !value.is_empty()) {
        Some(data_dirs) => {
            dirs.extend(env::split_paths(&data_dirs).filter(|dir| dir.is_absolute()));
        }
        None => {
            dirs.push(PathBuf::from("/usr/local/share"));
            dirs.push(PathBuf::from("/usr/share"));
        }
    }
    dirs.into_iter()
        .map(|dir| dir.join("applications"))
        .collect()
}

/// Whether the desktop entry exists. `xdg-settings` resolves the entry's command before it accepts
/// a handler, so without the entry the request fails with no message of its own.
fn desktop_entry_installed() -> bool {
    applications_dirs()
        .iter()
        .any(|dir| dir.join(DESKTOP_ID).is_file())
}

pub(crate) fn is_default() -> Option<bool> {
    let output = Command::new("xdg-settings")
        .args(["get", "default-web-browser"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim() == DESKTOP_ID)
}

pub(crate) fn make_default() -> Result<(), String> {
    if !desktop_entry_installed() {
        return Err(format!(
            "{DESKTOP_ID} is not installed, so the desktop cannot open links in Elaris."
        ));
    }
    let output = Command::new("xdg-settings")
        .args(["set", "default-web-browser", DESKTOP_ID])
        .output()
        .map_err(|error| format!("xdg-settings could not run: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let message = stderr.trim();
    if !message.is_empty() {
        return Err(message.to_owned());
    }
    Err(match output.status.code() {
        Some(code) => format!("xdg-settings could not set the default browser (exit code {code})."),
        None => "xdg-settings could not set the default browser.".to_owned(),
    })
}
