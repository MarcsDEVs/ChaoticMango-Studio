// Copyright (C) 2026 ItsAlphaNeon
// Copyright (C) 2026 thacer13
// Copyright (C) 2026 Artig3nce
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! Lemon Studio: the application window.

// Plugin windows exist on Windows, Linux and macOS (`plugin_window`): elsewhere what only they reach (the Misc tab, the
// window and preset menus, their requests) is built but unused. Those builds still report real dead code.
#![cfg_attr(not(plugin_windows), allow(dead_code))]

/// Diagnostic builds (`--features rt-audit`): counts allocations by thread role so the tests can assert the audio
/// callback and feeder never allocate in steady state.
#[cfg(feature = "rt-audit")]
#[global_allocator]
static AUDIO_AUDIT_ALLOCATOR: os_dsp::rt_audit::Allocator = os_dsp::rt_audit::Allocator;

mod app;
mod arpeggiate;
#[cfg(test)]
mod audio_bench;
mod audio_cfg;
mod audio_file;
mod audiolog;
mod auto_close;
mod auto_tools;
mod autoscroll;
mod baby;
mod backup;
mod browser;
mod cable;
mod capture;
mod chop;
mod chords;
mod citrus;
mod claw;
mod clip_colors;
mod clock;
mod cpu;
#[cfg(target_os = "linux")]
mod cpu_dma_latency;
mod data_folder;
mod device;
mod dialog;
mod drum_chop;
mod enable_groups;
mod export;
mod export_form;
mod factory_folder;
#[cfg(windows)]
mod file_assoc;
mod filedlg;
mod flam;
mod flip;
mod freesound;
mod high_visibility;
mod history;
mod hold;
mod icons;
mod init;
mod keep_on_disk;
mod knobs;
mod layout;
mod levels;
mod lfo;
mod limit;
mod loading;
mod logo;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
mod menu_bar;
mod messages;
mod meters;
mod metronome;
mod midi_cfg;
mod midi_file;
mod midi_in;
mod midi_out;
mod midi_play;
#[cfg(target_os = "android")]
mod midi_shim;
mod misc;
mod misc_page;
mod missing;
mod mixer;
mod monitor;
mod note_names;
mod one_click;
#[cfg(test)]
mod open_bench;
mod osc3;
mod palette;
mod params;
mod pattern_render;
mod patterns;
mod perf;
mod piano;
mod piano_dlg;
mod piano_snap;
mod piano_split;
mod piano_tools;
mod pitch_job;
mod playlist;
mod plugin_db;
mod plugin_manager;
mod plugin_menu;
mod plugin_picker;
mod plugin_popup;
mod plugin_rebuild;
mod plugin_scan;
#[cfg(plugin_windows)]
mod plugin_window;
mod plugins;
mod ppi;
mod prefs;
mod presets;
mod preview_track;
mod project_files;
mod project_forms;
mod project_info;
mod project_picker;
mod project_plugins;
mod quantize;
mod rack;
mod randomize;
mod recent;
mod record;
mod remote;
mod render;
mod rolling;
#[cfg(target_os = "linux")]
mod rt;
mod sample_pack;
mod save_form;
mod score_log;
mod scroll_speed;
mod search_folders;
mod settings_file;
mod shortcuts;
mod smooth;
mod snap;
mod song_pos;
mod sound_kit;
mod splash;
mod stall;
mod step_edit;
mod strum;
mod tapper;
mod templates;
mod theme_adjust;
mod theme_library;
mod timesig;
mod tool_cursor;
mod toolbar;
mod tooltip;
mod touch;
#[cfg(target_os = "android")]
mod touch_mouse;
mod transport;
mod typein;
mod views;
mod wallpaper;
mod waves;
mod win_clamp;
mod yabridge;
mod zipped;

#[cfg(target_os = "android")]
mod mobile;

include!("main_body.rs");

#[cfg(not(target_os = "android"))]
fn main() {
    main_impl();
}

// Android runs the cdylib (`crates/os-android`), not this bin; cargo still wants a main.
#[cfg(target_os = "android")]
fn main() {}
