//! One command table for every front end: the desktop app (Tauri `invoke`)
//! and `mwm serve` (HTTP) both call `call(cmd, args)`. Argument names are the
//! camelCase keys the UI sends.

use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::{apps, cleaner, disk, drivers, dupes, files, jobs, keys, procs, remote, server, shred, startup, sys, toolkit, updater};

fn arg<T: DeserializeOwned>(a: &Value, k: &str) -> Result<T, String> {
    serde_json::from_value(a.get(k).cloned().unwrap_or(Value::Null)).map_err(|e| format!("argument `{k}`: {e}"))
}

fn ok<T: serde::Serialize>(v: T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

fn e<T: serde::Serialize>(r: anyhow::Result<T>) -> Result<Value, String> {
    r.map_err(|x| x.to_string()).and_then(ok)
}

/// Commands that change the machine. `mwm serve --read-only` refuses them.
pub fn is_mutating(cmd: &str) -> bool {
    matches!(
        cmd,
        "appliance_action" | "media_app_scan" | "media_app_update" | "cleaner_clean" | "app_uninstall" | "leftovers_remove" | "startup_set" | "service_mode" | "update_apply" | "dupes_remove"
            | "shred_paths" | "wipe_free" | "procs_kill" | "files_mkdir" | "files_rename" | "files_transfer" | "files_delete"
            | "files_pack" | "files_unpack" | "files_multi_rename" | "files_write" | "toolkit_run" | "server_action"
            | "conn_save" | "conn_remove" | "guest_docker_action" | "deploy_node" | "pve_op" | "pve_create_lxc"
            | "lab_quarantine" | "lab_quarantine_restore" | "lab_quarantine_delete"
            | "arkana_configure" | "arkana_connect_lxc" | "arkana_install" | "arkana_control" | "arkana_tool" | "arkana_analyze"
            | "arr_mcp_configure" | "arr_mcp_call" | "pve_mcp_configure" | "pve_mcp_call_write"
            | "hestia_action" | "hestia_dns_add" | "hestia_dns_delete"
            | "rescue_fetch" | "integrity_baseline" | "integrity_verify"
            | "explorer_takeover_set"
            | "lxc_fs_write" | "lxc_fs_mkdir" | "lxc_fs_delete" | "lxc_updates_policy_set" | "lxc_updates_scan" | "lxc_updates_apply" | "pve_updates_policy_set" | "pve_updates_scan" | "pve_updates_apply" | "docker_updates_policy_set" | "docker_updates_scan" | "docker_updates_apply"
            | "vault_store"
            | "offload_policy_set" | "offload_run" | "offload_guard_now"
    )
}

/// Like `is_mutating`, but looks inside `remote_call` at the proxied command.
pub fn is_mutating_call(cmd: &str, args: &Value) -> bool {
    if cmd == "remote_call" {
        return args.get("cmd").and_then(|c| c.as_str()).map(is_mutating).unwrap_or(true);
    }
    is_mutating(cmd)
}

pub fn call(cmd: &str, a: &Value) -> Result<Value, String> {
    match cmd {
        "system_info" => ok(sys::info()),
        "ai_mode_plan" => crate::ai_mode::plan(a),
        "cleaner_scan" => ok(cleaner::scan_all()),
        "cleaner_clean" => ok(cleaner::clean(&arg::<Vec<String>>(a, "ids")?)),
        "apps_list" => ok(apps::list(arg::<Option<bool>>(a, "store")?.unwrap_or(false))),
        "app_uninstall" => ok(apps::uninstall(&arg(a, "app")?, arg::<Option<bool>>(a, "quiet")?.unwrap_or(false))),
        "app_leftovers" => ok(apps::leftovers(&arg(a, "app")?)),
        "leftovers_remove" => ok(apps::remove_leftovers(&arg::<Vec<apps::Leftover>>(a, "items")?)),
        "startup_list" => ok(startup::list()),
        "startup_set" => ok(startup::set_enabled(&arg::<String>(a, "id")?, arg(a, "enabled")?)),
        "service_mode" => ok(startup::set_service_mode(&arg::<String>(a, "name")?, &arg::<String>(a, "mode")?)),
        "updates_list" => e(updater::list()),
        "update_apply" => ok(updater::apply(&arg::<String>(a, "id")?)),
        "dupes_find" => {
            let roots: Vec<PathBuf> = arg::<Vec<String>>(a, "roots")?.into_iter().map(PathBuf::from).collect();
            ok(dupes::find(&roots, arg::<Option<u64>>(a, "minSize")?.unwrap_or(1), false))
        }
        "dupes_remove" => {
            let (removed, failed) = dupes::remove(&arg::<Vec<String>>(a, "paths")?);
            ok(json!({ "removed": removed, "failed": failed }))
        }
        "disk_analyze" => ok(disk::analyze(&PathBuf::from(arg::<String>(a, "root")?), 60)),
        "shred_paths" => ok(shred::shred(&arg::<Vec<String>>(a, "paths")?, arg::<Option<u32>>(a, "passes")?.unwrap_or(1))),
        "wipe_free" => e(shred::wipe_free_space(&arg::<String>(a, "dir")?)),
        "drivers_list" => ok(drivers::list()),
        "procs_list" => ok(procs::list()),
        "procs_kill" => ok(procs::kill(&arg::<Vec<u32>>(a, "pids")?)),
        "reveal" => e(sys::reveal(&arg::<String>(a, "path")?)),
        "launch_tool" => e(sys::launch_tool(&arg::<String>(a, "tool")?)),
        // Commander
        "files_roots" => ok(files::roots()),
        "files_list" => e(files::list(&arg::<String>(a, "dir")?)),
        "files_mkdir" => e(files::mkdir(&arg::<String>(a, "parent")?, &arg::<String>(a, "name")?)),
        "files_rename" => e(files::rename(&arg::<String>(a, "path")?, &arg::<String>(a, "name")?)),
        "files_conflicts" => ok(files::conflicts(&arg::<Vec<String>>(a, "sources")?, &arg::<String>(a, "dest")?)),
        "files_transfer" => ok(files::transfer(arg(a, "sources")?, arg(a, "dest")?, arg::<Option<String>>(a, "mode")?.unwrap_or_else(|| "skip".into()), arg::<Option<bool>>(a, "isMove")?.unwrap_or(false))),
        "files_delete" => ok(files::delete(arg(a, "paths")?, arg::<Option<bool>>(a, "permanent")?.unwrap_or(false))),
        "files_pack" => ok(files::pack(arg(a, "sources")?, arg(a, "archive")?)),
        "files_unpack" => ok(files::unpack(arg(a, "archive")?, arg(a, "dest")?)),
        "files_search" => ok(files::search(arg(a, "root")?, arg::<Option<String>>(a, "pattern")?.unwrap_or_default(), arg::<Option<String>>(a, "text")?.unwrap_or_default())),
        "files_preview" => e(files::preview(&arg::<String>(a, "path")?)),
        "files_props" => e(files::properties(&arg::<String>(a, "path")?)),
        "files_dir_sizes" => ok(files::dir_sizes(&arg::<Vec<String>>(a, "paths")?)),
        "files_multi_rename" => e(files::multi_rename(&arg::<Vec<(String, String)>>(a, "plan")?)),
        "files_write" => e(files::write_text(&arg::<String>(a, "path")?, &arg::<String>(a, "text")?)),
        "open_default" => e(sys::open_default(&arg::<String>(a, "path")?)),
        "edit_file" => e(sys::edit(&arg::<String>(a, "path")?)),
        "terminal" => e(sys::terminal(&arg::<String>(a, "dir")?)),
        // Jobs
        "jobs_list" => ok(jobs::list()),
        "job_cancel" => {
            jobs::cancel(arg(a, "id")?);
            ok(true)
        }
        "jobs_clear" => {
            jobs::clear_finished();
            ok(true)
        }
        // Toolkit
        "toolkit_tasks" => ok(toolkit::TASKS.to_vec()),
        "toolkit_run" => e(toolkit::run_task(&arg::<String>(a, "id")?)),
        "toolkit_report" => ok(toolkit::report()),
        "toolkit_security" => ok(toolkit::security()),
        "toolkit_events" => ok(toolkit::events()),
        "toolkit_network" => ok(toolkit::network()),
        "toolkit_wifi" => ok(toolkit::wifi()),
        "keys_list" => ok(keys::list()),
        "vault_load" => e(crate::vault::load()),
        "vault_store" => e(crate::vault::store(&arg::<String>(a, "expectedRevision")?, a.get("blob").ok_or("missing encrypted vault blob")?)),
        // Offline malware triage and the user's own Arkana instance.
        "lab_analyze" => e(crate::lab::analyze(&arg::<String>(a, "path")?)),
        "lab_av_scan" => e(crate::lab::av_scan(&arg::<String>(a, "path")?)),
        "lab_quarantine" => e(crate::lab::quarantine(&arg::<String>(a, "path")?, &arg::<Option<String>>(a, "reason")?.unwrap_or_default())),
        "lab_quarantine_list" => ok(crate::lab::quarantine_list()),
        "lab_quarantine_restore" => e(crate::lab::quarantine_restore(&arg::<String>(a, "id")?)),
        "lab_quarantine_delete" => e(crate::lab::quarantine_delete(&arg::<String>(a, "id")?)),
        "arkana_status" => ok(crate::arkana::status()),
        "arkana_configure" => e(crate::arkana::configure(&arg::<String>(a, "url")?, &arg::<Option<String>>(a, "key")?.unwrap_or_default(), &arg::<Option<String>>(a, "samplesDir")?.unwrap_or_default())),
        "arkana_connect_lxc" => e(crate::arkana::connect_lxc(&arg::<String>(a, "vmid")?)),
        "arkana_install" => ok(crate::arkana::install(&arg::<Option<String>>(a, "repo")?.unwrap_or_default(), &arg::<Option<String>>(a, "dir")?.unwrap_or_default(), arg::<Option<bool>>(a, "lan")?.unwrap_or(false))),
        "arkana_control" => e(crate::arkana::control(&arg::<String>(a, "action")?)),
        "arkana_tools" => e(crate::arkana::tools()),
        "arkana_tool" => e(crate::arkana::tool(&arg::<String>(a, "name")?, a.get("args").unwrap_or(&Value::Null))),
        "arkana_analyze" => e(crate::arkana::analyze(&arg::<String>(a, "path")?)),
        "plugins_list" => e(crate::plugins::list()),
        "app_latest_release" => e(crate::release::latest()),
        "appliance_status" => e(crate::appliances::status()),
        "device_map" => {
            let path = crate::util::data_dir().join("device-map.json");
            let value = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).unwrap_or_else(|| json!({"devices": []}));
            let rows = value.get("devices").and_then(Value::as_array).ok_or("device map must contain a devices array")?;
            let allowed = ["id", "name", "kind", "icon", "role", "address", "state", "detail", "go", "action"];
            let devices = rows.iter().map(|row| {
                let mut clean = serde_json::Map::new();
                for key in allowed { if let Some(value) = row.get(key) { clean.insert(key.into(), value.clone()); } }
                Value::Object(clean)
            }).collect::<Vec<_>>();
            Ok(json!({"devices": devices}))
        },
        "appliance_action" => e(crate::appliances::action(&arg::<String>(a, "action")?, &arg::<Option<String>>(a, "service")?.unwrap_or_default())),
        "media_app_report" => e(crate::appliances::media_report()),
        "media_app_scan" => e(crate::appliances::media_job("scan", "")),
        "media_app_update" => e(crate::appliances::media_job("update", &arg::<String>(a, "vmid")?)),
        "fleet_inventory" => e(crate::fleet_inventory::read()),
        "arr_mcp_status" => ok(crate::mcp_arr::status()),
        "arr_mcp_configure" => e(crate::mcp_arr::configure(&arg::<String>(a, "url")?)),
        "arr_mcp_tools" => e(crate::mcp_arr::tools()),
        "arr_mcp_call" => e(crate::mcp_arr::call(&arg::<String>(a, "name")?, a.get("args").unwrap_or(&Value::Null))),
        "pve_mcp_status" => ok(crate::mcp_proxmox::status()),
        "pve_mcp_configure" => e(crate::mcp_proxmox::configure(&arg::<String>(a, "url")?)),
        "pve_mcp_tools" => e(crate::mcp_proxmox::tools()),
        "pve_mcp_call_read" => e(crate::mcp_proxmox::call(&arg::<String>(a, "name")?, a.get("args").unwrap_or(&Value::Null), false)),
        "pve_mcp_call_write" => e(crate::mcp_proxmox::call(&arg::<String>(a, "name")?, a.get("args").unwrap_or(&Value::Null), true)),
        // HestiaCP hosting (via the hosting LXC)
        "hestia_users" => e(crate::hestia::users()),
        "hestia_domains" => e(crate::hestia::domains()),
        "hestia_dns" => e(crate::hestia::dns(&arg::<String>(a, "user")?, &arg::<String>(a, "domain")?)),
        "hestia_action" => e(crate::hestia::action(&arg::<String>(a, "user")?, &arg::<String>(a, "domain")?, &arg::<String>(a, "action")?)),
        "hestia_dns_add" => e(crate::hestia::dns_add(&arg::<String>(a, "user")?, &arg::<String>(a, "domain")?, &arg::<String>(a, "type")?, &arg::<String>(a, "value")?)),
        "hestia_dns_delete" => e(crate::hestia::dns_delete(&arg::<String>(a, "user")?, &arg::<String>(a, "domain")?, &arg::<String>(a, "id")?)),
        // Rescue catalog (MRI replacement), integrity (FMOD), hardware (CPU-Z/GPU-Z)
        "rescue_catalog" => ok(crate::rescue::catalog()),
        "rescue_fetch" => e(crate::rescue::fetch(&arg::<String>(a, "id")?)),
        "rescue_locate" => e(crate::rescue::locate(&arg::<String>(a, "id")?)),
        "integrity_status" => ok(crate::integrity::status()),
        "integrity_baseline" => e(crate::integrity::baseline(arg::<Option<Vec<String>>>(a, "roots")?)),
        "integrity_verify" => e(crate::integrity::verify()),
        "hardware_overview" => ok(crate::hardware::overview()),
        // Windows Explorer takeover + deep-link into Commander
        "explorer_takeover_status" => e(crate::explorer::status()),
        "explorer_takeover_set" => e(crate::explorer::set_takeover(arg::<bool>(a, "enabled")?)),
        "pending_open_dir" => ok(crate::sys::take_pending_dir().unwrap_or_default()),
        // Servers (Proxmox / Unraid / ZFS / Docker / SMART)
        "server_info" => e(server::info_on(&arg::<Option<String>>(a, "node")?.unwrap_or_default())),
        "pve_overview" => e(crate::pve::overview()),
        "pve_provision_options" => e(crate::pve::provision_options()),
        "pve_create_lxc" => e(crate::pve::create_lxc(a.get("params").unwrap_or(&Value::Null))),
        "lxc_updates_report" => e(crate::lxc_updates::report()),
        "lxc_updates_policy" => e(crate::lxc_updates::policy()),
        "lxc_updates_policy_set" => e(crate::lxc_updates::set_policy(&arg::<Vec<String>>(a, "ids")?)),
        "lxc_updates_scan" => e(crate::lxc_updates::scan()),
        "lxc_updates_apply" => e(crate::lxc_updates::apply(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?)),
        "pve_updates_report" => e(crate::pve_updates::report()),
        "pve_updates_policy" => e(crate::pve_updates::policy()),
        "pve_updates_policy_set" => e(crate::pve_updates::set_policy(&arg::<Vec<String>>(a, "nodes")?)),
        "pve_updates_scan" => e(crate::pve_updates::scan()),
        "pve_updates_apply" => e(crate::pve_updates::apply(&arg::<String>(a, "node")?)),
        "docker_updates_report" => e(crate::docker_updates::report()),
        "docker_updates_policy" => e(crate::docker_updates::policy()),
        "docker_updates_policy_set" => e(crate::docker_updates::set_policy(&arg::<Vec<Value>>(a, "items")?)),
        "docker_updates_scan" => e(crate::docker_updates::scan()),
        "docker_updates_apply" => e(crate::docker_updates::apply(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "project")?)),
        "pve_guest" => e(crate::pve::guest(&arg::<String>(a, "node")?, &arg::<String>(a, "kind")?, &arg::<String>(a, "vmid")?)),
        "pve_op" => e(crate::pve::guest_op(&arg::<String>(a, "node")?, &arg::<String>(a, "kind")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "op")?, a.get("params").unwrap_or(&Value::Null))),
        "pve_task_log" => e(crate::pve::task_log(&arg::<String>(a, "node")?, &arg::<String>(a, "upid")?)),
        "lxc_fs_list" => e(crate::lxc_fs::list(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "dir")?)),
        "lxc_fs_read" => e(crate::lxc_fs::read(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "path")?)),
        "lxc_fs_write" => e(crate::lxc_fs::write(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "path")?, &arg::<String>(a, "data")?)),
        "lxc_fs_mkdir" => e(crate::lxc_fs::mkdir(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "path")?)),
        "lxc_fs_delete" => e(crate::lxc_fs::delete(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "path")?)),
        "deploy_node" => e(server::deploy_node(&arg::<String>(a, "node")?)),
        "server_action" => e(server::action(&arg::<String>(a, "action")?, &arg::<Option<String>>(a, "target")?.unwrap_or_default())),
        "guest_docker" => e(server::guest_docker(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?)),
        "guest_docker_action" => e(server::guest_docker_action(&arg::<String>(a, "node")?, &arg::<String>(a, "vmid")?, &arg::<String>(a, "action")?, &arg::<Option<String>>(a, "target")?.unwrap_or_default())),
        "docker_scan_cluster" => ok(server::docker_scan_cluster()),
        // This machine's own server (desktop "Remote access" switch).
        "remote_access_status" => ok(crate::web::ra_status()),
        "remote_access_start" => e(crate::web::ra_start(&arg::<Option<String>>(a, "bind")?.unwrap_or_else(|| "0.0.0.0:7777".into()), arg::<Option<bool>>(a, "readOnly")?.unwrap_or(false))),
        "remote_access_stop" => e(crate::web::ra_stop()),
        "remote_access_new_token" => ok(crate::web::ra_new_token()),
        // Other machines
        "conn_list" => ok(remote::list()),
        "conn_save" => e(remote::save(arg(a, "id")?, &arg::<String>(a, "name")?, &arg::<String>(a, "url")?, &arg::<Option<String>>(a, "token")?.unwrap_or_default())),
        "conn_remove" => e(remote::remove(&arg::<String>(a, "id")?)),
        // Move Weight: heavy folders to your own server, and keep them off.
        "offload_status" => ok(crate::offload::status()),
        "offload_policy_set" => e(crate::offload::set_policy(&arg::<crate::offload::Policy>(a, "policy")?)),
        "offload_server_check" => ok(crate::offload::server_check()),
        "offload_scan" => ok(crate::offload::scan_job()),
        "offload_run" => ok(crate::offload::run_job(arg::<Vec<String>>(a, "paths")?)),
        "offload_guard_now" => {
            std::thread::spawn(crate::offload::guard_run);
            ok(true)
        }
        "remote_call" => remote::call(&arg::<String>(a, "id")?, &arg::<String>(a, "cmd")?, a.get("args").unwrap_or(&Value::Null)),
        other => Err(format!("unknown command `{other}`")),
    }
}
