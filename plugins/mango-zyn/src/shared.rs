// Copyright (C) 2026 Chaotic Mango contributors
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio

//! The parameter model Mango Zyn's editor and audio thread share: Zyn's rtosc schema, concrete paths for part 0 /
//! kit 0, the values (atomically read by the editor), and the fixed-size command queue the editor fills.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, RwLock};

use os_zyn_sys::ZynEngine;

/// Longest path/name this editor handles. Real Zyn part paths are shorter; anything else is skipped.
pub const PATH_MAX: usize = 256;

/// One numeric Zyn parameter.
pub struct Param {
    pub path: String,
    pub name: String,
    pub min: f32,
    pub max: f32,
    pub is_int: bool,
    /// A boolean control (`t` in Zyn's schema): drawn as an on/off switch, 0 or 1.
    pub is_toggle: bool,
    /// The lower end of a logarithmic range (`range[2]` in Zyn's schema), when it has one.
    pub log_min: Option<f32>,
    value: AtomicU32,
}

impl Param {
    pub fn value(&self) -> f32 {
        f32::from_bits(self.value.load(Ordering::Relaxed))
    }

    pub fn set(&self, value: f32) {
        self.value
            .store(value.clamp(self.min, self.max).to_bits(), Ordering::Relaxed);
    }

    pub fn normalized(&self) -> f32 {
        if let Some(log_min) = self.log_min.filter(|m| *m > 0.0 && self.max > *m) {
            let v = self.value().max(log_min);
            ((v.ln() - log_min.ln()) / (self.max.ln() - log_min.ln())).clamp(0.0, 1.0)
        } else if self.max > self.min {
            ((self.value() - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    pub fn plain(&self, normalized: f32) -> f32 {
        let n = normalized.clamp(0.0, 1.0);
        let v = if let Some(log_min) = self.log_min.filter(|m| *m > 0.0 && self.max > *m) {
            (log_min.ln() + n * (self.max.ln() - log_min.ln())).exp()
        } else {
            self.min + n * (self.max - self.min)
        };
        if self.is_int { v.round() } else { v }
    }
}

/// A parameter edit from the editor. Fixed size: the audio thread never allocates or frees to apply one.
#[derive(Clone, Copy)]
pub struct ParamCmd {
    pub path: [u8; PATH_MAX],
    pub len: u16,
    pub value: f32,
    pub is_int: bool,
    pub index: u32,
}

impl ParamCmd {
    pub fn path(&self) -> &str {
        std::str::from_utf8(&self.path[..usize::from(self.len)]).unwrap_or("")
    }
}

/// What the plugin and its editor share.
pub struct ZynShared {
    pub params: RwLock<Arc<Vec<Param>>>,
    /// Values edited in the browser, as JSON path→{v,i}; applied over the captured XML on load.
    overrides: Arc<RwLock<String>>,
    tx: SyncSender<ParamCmd>,
}

impl ZynShared {
    pub fn new(overrides: Arc<RwLock<String>>) -> (Arc<ZynShared>, Receiver<ParamCmd>) {
        let (tx, rx) = sync_channel(256);
        (
            Arc::new(ZynShared {
                params: RwLock::new(Arc::new(Vec::new())),
                overrides,
                tx,
            }),
            rx,
        )
    }

    /// Queues an edit; a full queue drops it (the next drag event follows at once).
    pub fn set(&self, index: usize, value: f32) {
        let Ok(params) = self.params.read() else {
            return;
        };
        let Some(param) = params.get(index) else {
            return;
        };
        let path = param.path.as_bytes();
        if path.len() > PATH_MAX {
            return;
        }
        let mut cmd = ParamCmd {
            path: [0; PATH_MAX],
            len: path.len() as u16,
            value,
            is_int: param.is_int,
            index: index as u32,
        };
        cmd.path[..path.len()].copy_from_slice(path);
        let _ = self.tx.try_send(cmd);
        if let Ok(mut text) = self.overrides.write() {
            let mut map: std::collections::BTreeMap<String, serde_json::Value> =
                serde_json::from_str(&text).unwrap_or_default();
            map.insert(
                param.path.clone(),
                serde_json::json!({ "v": value, "i": param.is_int }),
            );
            if let Ok(json) = serde_json::to_string(&map) {
                *text = json;
            }
        }
    }

    pub fn params(&self) -> Arc<Vec<Param>> {
        self.params.read().map(|p| p.clone()).unwrap_or_default()
    }
}

/// Builds the concrete part-0/kit-0 parameter list from Zyn's schema and queries every current value. Control thread.
pub fn build(engine: &mut ZynEngine, shared: &ZynShared) -> Arc<Vec<Param>> {
    let schema = sanitize_schema(&engine.schema());
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&schema) else {
        return Arc::new(Vec::new());
    };
    let Some(entries) = value.get("parameter").and_then(|p| p.as_array()) else {
        return Arc::new(Vec::new());
    };
    let mut seen = HashSet::new();
    let mut params = Vec::new();
    for entry in entries {
        let Some(raw_path) = entry.get("path").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(kind) = entry.get("type").and_then(|v| v.as_str()) else {
            continue;
        };
        if !matches!(kind, "f" | "i" | "c" | "t") {
            continue;
        }
        let range = entry.get("range").and_then(|v| v.as_array());
        // Zyn's booleans have no range: they are 0/1 switches, not 0..127 controls.
        let is_toggle = kind == "t";
        let min = if is_toggle {
            0.0
        } else {
            range
                .and_then(|r| r.first())
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32
        };
        let max = if is_toggle {
            1.0
        } else {
            range
                .and_then(|r| r.get(1))
                .and_then(|v| v.as_f64())
                .unwrap_or(if kind == "f" { 1.0 } else { 127.0 }) as f32
        };
        let max = if max > min { max } else { min + 1.0 };
        let log_min = range
            .and_then(|r| r.get(2))
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| *v > 0.0);
        let default = entry
            .get("default")
            .and_then(|v| v.as_str())
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(if is_toggle { 0.0 } else { (min + max) * 0.5 });
        let label = entry
            .get("shortname")
            .or_else(|| entry.get("name"))
            .and_then(|v| v.as_str())
            .unwrap_or(raw_path);
        for path in expand(raw_path) {
            if path.is_empty()
                || path == "/last_xmz"
                || path.starts_with("/config/")
                || !seen.insert(path.clone())
            {
                continue;
            }
            let part = part_number(&path);
            let name = match part {
                Some(n) if n > 0 => format!("{label} · P{n}"),
                _ => label.to_string(),
            };
            let param = Param {
                path,
                name,
                min,
                max,
                is_int: matches!(kind, "i" | "c"),
                is_toggle,
                log_min,
                value: AtomicU32::new(default.clamp(min, max).to_bits()),
            };
            if let Some(v) = engine.param(&param.path) {
                param.set(v);
            }
            params.push(param);
        }
    }
    let params = Arc::new(params);
    if let Ok(mut slot) = shared.params.write() {
        *slot = params.clone();
    }
    params
}

/// Zyn's schema dumper writes C++ float literals (`10.0f`, `"0.0f"`), which are not JSON. Drop the `f` where it
/// follows a digit and ends a token; the rest is valid JSON.
fn sanitize_schema(schema: &str) -> String {
    let mut out = String::with_capacity(schema.len());
    let mut chars = schema.chars().peekable();
    let (mut previous, mut before) = ('\0', '\0');
    while let Some(c) = chars.next() {
        if c == 'f' {
            let next = chars.peek().copied();
            let ends =
                next.is_none_or(|n| matches!(n, ',' | ']' | '}' | '"' | ' ' | '\n' | '\r' | '\t'));
            if ends && previous == '.' && before.is_ascii_digit() {
                // `0.f` is not a JSON number; write the zero the suffix replaced.
                out.push('0');
                (before, previous) = (previous, '0');
                continue;
            }
            if ends && previous.is_ascii_digit() {
                (before, previous) = (previous, c);
                continue;
            }
        }
        out.push(c);
        (before, previous) = (previous, c);
    }
    out
}

/// Expands the first range (`/part[0,15]/...`) to all parts; later ranges (kit, voice) take their first index.
fn expand(path: &str) -> Vec<String> {
    let Some(open) = path.find('[') else {
        return vec![path.to_string()];
    };
    let Some(close) = path[open..].find(']').map(|i| open + i) else {
        return vec![path.to_string()];
    };
    let mut numbers = path[open + 1..close].split(',');
    let first = numbers.next().and_then(|v| v.trim().parse::<i32>().ok());
    let last = numbers.next().and_then(|v| v.trim().parse::<i32>().ok());
    let (Some(first), Some(last)) = (first, last) else {
        return vec![concrete(path)];
    };
    if last <= first || last - first > 15 {
        return vec![concrete(path)];
    }
    (first..=last)
        .map(|n| replace_first(path, open, close, n))
        .collect()
}

fn replace_first(path: &str, open: usize, close: usize, n: i32) -> String {
    let mut out = String::with_capacity(path.len());
    out.push_str(&path[..open]);
    out.push_str(&n.to_string());
    out.push_str(&path[close + 1..]);
    concrete(&out)
}

fn part_number(path: &str) -> Option<i32> {
    let rest = path.strip_prefix("/part")?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// `/part[0,15]/kit[0,15]/...` → `/part0/kit0/...`: the editor edits one concrete path.
fn concrete(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let close = open + close;
        let first = rest[open + 1..close]
            .split(',')
            .next()
            .unwrap_or("0")
            .trim();
        out.push_str(if first.is_empty() { "0" } else { first });
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_take_the_first_part_and_kit() {
        assert_eq!(
            concrete("/part[0,15]/kit[0,15]/padpars"),
            "/part0/kit0/padpars"
        );
        assert_eq!(concrete("/Pvolume"), "/Pvolume");
        assert_eq!(concrete("/sysefx[0,3]/preset"), "/sysefx0/preset");
    }

    #[test]
    fn builds_the_browser_from_zyn() {
        let mut engine = ZynEngine::new(48_000.0, 256).expect("engine");
        let schema = engine.schema();
        assert!(schema.contains("\"parameter\""), "schema has parameters");
        assert!(
            serde_json::from_str::<serde_json::Value>(&sanitize_schema(&schema)).is_ok(),
            "the sanitized schema is JSON"
        );
        let (shared, _rx) = ZynShared::new(Arc::new(RwLock::new(String::new())));
        let params = build(&mut engine, &shared);
        assert!(
            params.len() > 100,
            "the browser lists Zyn's numeric controls, got {}",
            params.len()
        );
        assert!(
            params.iter().any(|p| p.path == "/Pvolume"),
            "the master volume is in the browser"
        );
        assert!(
            params.iter().all(|p| p.max > p.min),
            "every slider has a range"
        );
    }
}
