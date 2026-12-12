//! MWM - Move Weight Manager.
//!
//! The engine behind the desktop app and the `mwm` CLI. Every module exposes
//! the same API on every OS; platform differences live behind `cfg` inside
//! each module, so the UI never has to care where it is running.

pub mod api;
mod ai_mode;
pub mod appliances;
pub mod arkana;
pub mod apps;
pub mod cleaner;
pub mod disk;
pub mod drivers;
pub mod dupes;
pub mod explorer;
pub mod files;
pub mod fleet_inventory;
pub mod jobs;
pub mod keys;
pub mod lab;
pub mod lxc_fs;
pub mod lxc_updates;
pub mod pve_updates;
pub mod docker_updates;
pub mod mcp_arr;
pub mod mcp_proxmox;
pub mod offload;
pub mod plugins;
pub mod fsutil;
pub mod hestia;
pub mod hardware;
pub mod integrity;
pub mod rescue;
pub mod procs;
pub mod recycle;
pub mod release;
pub mod pve;
pub mod remote;
pub mod server;
pub mod shred;
pub mod startup;
pub mod sys;
pub mod toolkit;
pub mod updater;
pub mod util;
pub mod vault;
pub mod web;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
