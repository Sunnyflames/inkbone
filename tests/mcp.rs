//! Talks to the real server. No script may bring it down or write outside of its folder.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Server {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    root: PathBuf,
}

impl Server {
    fn start(name: &str) -> Server {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_inkbone"))
            .args(["mcp", "--root"])
            .arg(&root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Server { child, input, output, root }
    }
    fn raw(&mut self, line: &[u8]) -> Value {
        self.input.write_all(line).unwrap();
        self.input.write_all(b"\n").unwrap();
        self.input.flush().unwrap();
        let mut s = String::new();
        self.output.read_line(&mut s).unwrap();
        serde_json::from_str(&s).expect("the server is gone")
    }
    /// The text of the answer.
    fn eval(&mut self, args: Value) -> String {
        let m = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "inkbone_eval", "arguments": args } });
        let r = self.raw(m.to_string().as_bytes());
        assert_eq!(r["id"], 7);
        r["result"]["content"][0]["text"].as_str().unwrap().to_string()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

const DOT: &str = "canvas(100, 100)\ncircle(50, 50, 20) | fill(\"#f00\")";

#[test]
fn protocol() {
    let mut s = Server::start("protocol");
    let r = s.raw(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"banana"}}"#);
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(s.raw(b"\xff\xfe")["error"]["code"], -32700);
    assert_eq!(s.raw(b"[1, 2]")["error"]["code"], -32600);
    assert_eq!(s.raw(br#"{"jsonrpc":"2.0","id":2,"method":"nope"}"#)["error"]["code"], -32601);
    assert_eq!(
        s.raw(br#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#)["result"]["tools"].as_array().unwrap().len(),
        2
    );
}

#[test]
fn files_stay_inside_the_root() {
    let mut s = Server::start("files");
    let dot = format!("{DOT} | draw()");
    let r = s.eval(json!({ "code": dot, "out": ["a.png", "sub/b.sheet.png", "frames/"] }));
    assert!(r.contains("wrote a.png") && r.contains("wrote frames/"), "{r}");
    assert!(s.root.join("sub/b.sheet.png").exists() && s.root.join("frames/frame_0000.png").exists());
    assert!(s.eval(json!({ "code": dot, "out": "single.png" })).contains("wrote single.png"));
    for bad in
        ["../x.png", "C:/x.png", "/x.png", "\\\\host\\x.png", "a:b.png", "NUL.png", "dots./x.png", "x.txt", "", "/"]
    {
        let r = s.eval(json!({ "code": dot, "out": [bad] }));
        // A drive letter is an ordinary folder name with a colon outside of Windows, and refused as well.
        assert!(r.starts_with("error"), "{bad}: {r}");
    }
    assert!(s.eval(json!({ "code": dot, "scale": "2" })).contains("must be of type number"));
    assert!(s.eval(json!({ "code": dot, "sclae": 2 })).contains("unknown argument"));
    assert!(s.eval(json!({ "file": "../Cargo.toml" })).starts_with("error"));
}

#[cfg(unix)]
#[test]
fn links_do_not_lead_out() {
    let mut s = Server::start("links");
    let outside = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("outside");
    let _ = std::fs::remove_dir_all(&outside);
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("victim.txt"), "safe").unwrap();
    let link = |from: &str, to: &str| std::os::unix::fs::symlink(outside.join(to), s.root.join(from)).unwrap();
    link("dead.png", "new.png");
    link("s.spritesheet.json", "victim.txt");
    link("folder", "");
    let dot = format!("{DOT} | draw()");
    for out in ["dead.png", "s.spritesheet.png", "folder/x.png", "folder/"] {
        let r = s.eval(json!({ "code": dot, "out": [out] }));
        assert!(r.contains("leads out of the root folder"), "{out}: {r}");
    }
    assert_eq!(std::fs::read_to_string(outside.join("victim.txt")).unwrap(), "safe");
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 1);
}

#[test]
fn hostile_scripts_do_not_bring_it_down() {
    let mut s = Server::start("hostile");
    let many = |what: &str, n: usize| what.repeat(n);
    for script in [
        format!("{DOT}{} | draw()", many(" | move(0, 0)", 5000)),
        format!("x = 1{}", many(" + 1", 20000)),
        format!("x = {}1", many("not ", 20000)),
        format!("x = 1{}", many(" ** 1", 20000)),
        format!("x = {}1", many("1 if 0 else ", 20000)),
        format!("y = [0]\nx = y{}", many("[0]", 20000)),
        format!("def f(n) = 1 if n == 0 else {}f(n - 1){}\nf(58)", many("[", 90), many("]", 90)),
        "canvas(100, 100)\ncircle(0, 0, 1e60) | draw()".into(),
        "canvas(100, 100)\npath(\"M10 10 A1e9 1e9 0 1 0 -40 -40 Z\") | fill(\"#f00\") | move(100, 100) | draw()".into(),
        format!("{DOT} | scale(1e6) | scale(1e6) | scale(1e6) | draw()"),
        format!("{DOT} | glow(5, \"#fff\", 1e6) | draw()"),
        format!("{DOT} | blur(1e6) | draw()"),
        format!("{DOT} | shadow(1e6, 1e6, 1e6) | draw()"),
        format!(
            "{DOT} | opacity(sine(-1e6, 1e6)) | move(sine(-1e6, 1e6) * sine(1e6, 1e6), 0) | draw()\nclip(\"c\", 1)"
        ),
        "x = 1e999".into(),
        "def g(s, n) = s if n == 0 else g([s, s], n - 1)\ng(circle(1, 1, 1) | fill(\"#f00\"), 40) | draw()".into(),
        "def g(s, n) = s if n == 0 else g(group(s, s), n - 1)\ng(circle(1, 1, 1), 40) | fill(\"#f00\") | draw()".into(),
        format!("{DOT}\n").replace("circle", "def g(s, n) = s if n == 0 else g(group(s, s), n - 1)\nx = circle")
            + "g(x, 40) | draw()",
        "x = range(100000)\ny = [x + x for i in range(100000)]".into(),
    ] {
        let r = s.eval(json!({ "code": script, "preview": "still" }));
        assert!(r.starts_with("ok") || r.starts_with("error"), "{r}");
        assert!(!r.contains("hit a bug"), "{} ...\n{r}", &script[..script.len().min(200)]);
        assert_eq!(s.raw(br#"{"jsonrpc":"2.0","id":9,"method":"ping"}"#)["id"], 9);
    }
}
