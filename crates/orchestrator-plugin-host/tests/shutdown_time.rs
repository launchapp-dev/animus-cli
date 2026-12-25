//! How long [`PluginHost::shutdown`] takes for plugins that do and do not obey `exit`.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::{Duration, Instant};

use orchestrator_plugin_host::PluginHost;

/// A plugin that answers the `shutdown` request and then runs `after`.
fn plugin(dir: &Path, after: &str) -> std::path::PathBuf {
    let path = dir.join("animus-provider-test");
    let script = format!(
        "#!/bin/sh\nread -r request\nid=$(printf '%s' \"$request\" | sed 's/.*\"id\":\\([^,}}]*\\).*/\\1/')\n\
         printf '{{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{{}}}}\\n' \"$id\"\n{after}\n"
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

async fn shutdown_time(after: &str) -> Duration {
    let dir = tempfile::tempdir().unwrap();
    let host = PluginHost::spawn(&plugin(dir.path(), after), &[]).await.expect("spawn");
    let started = Instant::now();
    host.shutdown().await.expect("shutdown");
    started.elapsed()
}

/// Provider plugins built on animus-protocol v0.1.13.x ignore the `exit` notification and stop only at the end of
/// their input.
#[tokio::test]
async fn a_plugin_that_ignores_exit_stops_at_the_end_of_its_input() {
    let took = shutdown_time("while read -r line; do :; done").await;
    assert!(took < Duration::from_millis(1500), "waited for the forced end: {took:?}");
}

#[tokio::test]
async fn a_plugin_that_ignores_exit_and_the_end_of_its_input_is_still_killed() {
    let took = shutdown_time("exec sleep 30").await;
    assert!((Duration::from_millis(1900)..Duration::from_secs(8)).contains(&took), "{took:?}");
}
