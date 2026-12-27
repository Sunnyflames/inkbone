//! MCP server: JSON-RPC 2.0, one message per line on stdin and stdout.

use crate::SPEC;
use crate::job::{Job, Options};
use base64::Engine;
use serde_json::{Value as Json, json};
use std::fmt::Write as _;
use std::io::{BufRead, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

/// The report in a few lines, for people and for agents that count tokens.
pub fn text(report: &Json, files: &[String]) -> String {
    let mut s = String::new();
    let list = |k: &str| report[k].as_array().cloned().unwrap_or_default();
    let _ = writeln!(
        s,
        "ok: {} x {}, {} parts, {} bones",
        report["canvas"][0],
        report["canvas"][1],
        list("parts").len(),
        list("bones").len()
    );
    for c in list("clips") {
        if c["frames"] == 1 {
            continue;
        }
        let _ = write!(s, "clip {}: {} s, {} frames", c["name"], c["seconds"], c["frames"]);
        for k in ["motion", "loop_seam"] {
            if !c[k].is_null() {
                let _ = write!(s, ", {k} {}", c[k]);
            }
        }
        s.push('\n');
    }
    for (bone, tips) in report["tips"].as_object().into_iter().flatten() {
        let tips: Vec<String> = tips.as_array().into_iter().flatten().map(|p| format!("{},{}", p[0], p[1])).collect();
        let _ = writeln!(s, "tip of {bone} per frame (x,y): {}", tips.join(" "));
    }
    for w in list("warnings") {
        let _ = writeln!(s, "warning: {}", w.as_str().unwrap_or_default());
    }
    for f in files {
        let _ = writeln!(s, "wrote {f}");
    }
    s
}

fn tools() -> Json {
    json!([
        {
            "name": "inkbone_spec",
            "description": "The inkbone language: every function, with a worked example. Read it once before writing a script.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "inkbone_eval",
            "description": "Runs an inkbone script (2D drawing, bones, animation). Returns a report with warnings and a preview picture, and writes files if asked. Give either code or file.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "code": { "type": "string", "description": "The script itself" },
                    "file": { "type": "string", "description": "Path of a .ink file inside the root folder" },
                    "out": { "type": "array", "items": { "type": "string" }, "description": "Files to write inside the root folder: x.png, x.sheet.png, x.spritesheet.png, x.gif, x.apng, folder/" },
                    "preview": { "type": "string", "enum": ["still", "sheet", "none"], "description": "still: one moment. sheet: eight moments of the clip. Default: sheet if there is a clip" },
                    "time": { "type": "number", "description": "Moment of a still in seconds" },
                    "clip": { "type": "string" },
                    "scale": { "type": "number", "description": "Size factor of the files" },
                    "moments": { "type": "integer", "description": "Pictures on a sheet, default 8, up to 60" },
                    "trace": { "type": "array", "items": { "type": "string" }, "description": "Bones whose tip positions are listed for every frame, to check for sliding feet" },
                    "bones": { "type": "boolean", "description": "Draw the skeleton on top" }
                }
            }
        }
    ])
}

/// Only paths below the root folder are allowed.
fn inside(root: &Path, p: &str) -> Result<PathBuf, String> {
    let path = Path::new(p);
    if p.is_empty() || !path.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err(format!("{p}: only paths inside the root folder are allowed"));
    }
    // A link inside the root must not lead out of it.
    let full = root.join(path);
    let real = full.ancestors().find_map(|a| a.canonicalize().ok());
    if !real.is_some_and(|r| r.starts_with(root)) {
        return Err(format!("{p}: leads out of the root folder"));
    }
    Ok(full)
}

fn eval(root: &Path, a: &Json) -> Result<Vec<Json>, String> {
    let src = match (a["code"].as_str(), a["file"].as_str()) {
        (Some(c), None) => c.to_string(),
        (None, Some(f)) => std::fs::read_to_string(inside(root, f)?).map_err(|e| format!("{f}: {e}"))?,
        _ => return Err("give either `code` or `file`".into()),
    };
    let mut out = vec![];
    for f in a["out"].as_array().into_iter().flatten() {
        let f = f.as_str().ok_or("`out` must be a list of file names")?;
        let mut p = inside(root, f)?.to_string_lossy().into_owned();
        if f.ends_with(['/', '\\']) && !p.ends_with(['/', '\\']) {
            p.push('/');
        }
        out.push(p);
    }
    let opt = Options {
        out,
        time: a["time"].as_f64().unwrap_or(0.0),
        scale: a["scale"].as_f64(),
        clip: a["clip"].as_str().map(str::to_string),
        moments: a["moments"].as_u64().map(|n| n as usize),
        trace: a["trace"].as_array().into_iter().flatten().filter_map(|b| b.as_str().map(str::to_string)).collect(),
        bones: a["bones"].as_bool().unwrap_or(false),
        ..Default::default()
    };
    let job = Job::new(&src, opt)?;
    // Names as seen from the root folder, not full paths of this computer.
    let short =
        |f: String| Path::new(&f).strip_prefix(root).map_or(f.clone(), |p| p.to_string_lossy().replace('\\', "/"));
    let files: Vec<String> = job.export()?.into_iter().map(short).collect();
    let moving = job.scene.clips.iter().any(|c| c.frames() > 1);
    let pic = match a["preview"].as_str() {
        Some("none") => None,
        Some("still") => Some(job.still(700.0 / job.scene.width.max(job.scene.height))),
        Some("sheet") => Some(job.sheet(320.0)),
        None if moving => Some(job.sheet(320.0)),
        None => Some(job.still(700.0 / job.scene.width.max(job.scene.height))),
        Some(p) => return Err(format!("unknown preview \"{p}\"")),
    };
    let mut content = vec![json!({ "type": "text", "text": text(&job.report(), &files) })];
    if let Some(p) = pic {
        let data = base64::engine::general_purpose::STANDARD.encode(p.encode_png().map_err(|e| e.to_string())?);
        content.push(json!({ "type": "image", "data": data, "mimeType": "image/png" }));
    }
    Ok(content)
}

fn answer(root: &Path, m: &Json) -> Option<Json> {
    let id = m.get("id")?.clone();
    let ok = |r: Json| Some(json!({ "jsonrpc": "2.0", "id": id, "result": r }));
    let fail =
        |code: i32, msg: String| Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": msg } }));
    let p = &m["params"];
    match m["method"].as_str() {
        Some("initialize") => ok(json!({
            "protocolVersion": p["protocolVersion"].as_str().unwrap_or("2024-11-05"),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "inkbone", "version": env!("CARGO_PKG_VERSION") },
            "instructions": "Read inkbone_spec once, then write a script, run it with inkbone_eval, look at the preview and improve it."
        })),
        Some("ping") => ok(json!({})),
        Some("tools/list") => ok(json!({ "tools": tools() })),
        Some("tools/call") => {
            let r = match p["name"].as_str() {
                Some("inkbone_spec") => Ok(vec![json!({ "type": "text", "text": SPEC })]),
                Some("inkbone_eval") => {
                    let run = std::panic::AssertUnwindSafe(|| eval(root, &p["arguments"]));
                    std::panic::catch_unwind(run).unwrap_or_else(|_| Err("inkbone hit a bug with this script".into()))
                }
                n => return fail(-32602, format!("unknown tool {}", n.unwrap_or("(none)"))),
            };
            ok(match r {
                Ok(c) => json!({ "content": c }),
                Err(e) => {
                    json!({ "content": [{ "type": "text", "text": format!("error: {e}") }], "isError": true })
                }
            })
        }
        _ => fail(-32601, format!("unknown method {}", m["method"])),
    }
}

pub fn serve(root: PathBuf) -> ExitCode {
    let root = match root.canonicalize() {
        Ok(r) if r.is_dir() => r,
        _ => {
            eprintln!("error: {} is not a folder", root.display());
            return ExitCode::from(2);
        }
    };
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Json>(&line) {
            Ok(m) => answer(&root, &m),
            Err(_) => {
                Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "not valid JSON" } }))
            }
        };
        if let Some(r) = reply {
            let mut out = std::io::stdout().lock();
            if writeln!(out, "{r}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
    ExitCode::SUCCESS
}
