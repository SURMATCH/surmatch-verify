//! surmatch core: a gated 4-stage DoD workflow (define → tests → implement → verify).
//! All agent adapters and hooks call this binary; see core/WORKFLOW.md.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const STAGES: [&str; 5] = ["define", "tests", "implement", "verify", "done"];
const TEST_DIRS: [&str; 4] = ["tests", "test", "spec", "__tests__"];
/// Dependency and build folders never hold the project's own tests.
const SKIP_DIRS: [&str; 7] = [
    "node_modules",
    "target",
    "dist",
    "build",
    "venv",
    "vendor",
    "__pycache__",
];

pub struct Ctx {
    pub cwd: PathBuf,
    /// Root for global templates (default ~/.surmatch).
    pub home: PathBuf,
    pub stdin: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Out {
    pub code: i32,
    pub out: String,
    pub err: String,
}

fn ok(out: impl Into<String>) -> Out {
    Out {
        code: 0,
        out: out.into(),
        err: String::new(),
    }
}
fn fail(code: i32, err: impl Into<String>) -> Out {
    Out {
        code,
        out: String::new(),
        err: err.into(),
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub cmd: Option<String>,
    pub desc: String,
}

#[derive(Debug, PartialEq)]
pub struct Dod {
    pub task: String,
    pub items: Vec<Item>,
    pub errors: Vec<String>,
}

pub fn dod_skeleton(task: &str) -> String {
    format!(
        "# DoD: {task}\n\n## Task\nTODO: what is built, for whom, why, and what is out of scope.\n\n\
## Definition of Done\n<!-- one line per item:\n- [ ] D1 [auto] `command` — what exit 0 proves\n\
- [ ] D2 [judge] criterion the agent judges with evidence, user accepts\n\
- [ ] D3 [manual] check only the user can do\n-->\n"
    )
}

/// Parse dod.md. Errors list everything that blocks confirmation.
pub fn parse_dod(text: &str) -> Dod {
    let mut task = String::new();
    let mut items: Vec<Item> = Vec::new();
    let mut errors = Vec::new();
    let mut section = "";
    let mut in_comment = false;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with("<!--") {
            in_comment = !line.contains("-->");
            continue;
        }
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        if let Some(h) = line.strip_prefix("## ") {
            section = if h.eq_ignore_ascii_case("task") {
                "task"
            } else if h.to_lowercase().starts_with("definition of done") {
                "dod"
            } else {
                ""
            };
            continue;
        }
        match section {
            "task" if !line.is_empty() => {
                task.push_str(line);
                task.push('\n');
            }
            "dod" => {
                let Some(rest) = line
                    .strip_prefix("- [ ]")
                    .or_else(|| line.strip_prefix("- [x]"))
                else {
                    continue;
                };
                let rest = rest.trim();
                let (id, rest) = rest.split_once(' ').unwrap_or((rest, ""));
                let rest = rest.trim();
                let kind = rest
                    .strip_prefix('[')
                    .and_then(|r| r.split_once(']'))
                    .map(|(k, _)| k.to_string());
                let after = kind
                    .as_ref()
                    .map(|k| rest[k.len() + 2..].trim())
                    .unwrap_or(rest);
                let kind = kind.unwrap_or_default();
                if !["auto", "judge", "manual"].contains(&kind.as_str()) {
                    errors.push(format!(
                        "{id}: no verify method — tag it [auto] `cmd`, [judge] or [manual]"
                    ));
                    continue;
                }
                let mut cmd = None;
                let mut desc = after.to_string();
                if kind == "auto" {
                    let parts: Vec<&str> = after.splitn(3, '`').collect();
                    if parts.len() == 3 && !parts[1].trim().is_empty() && parts[0].is_empty() {
                        cmd = Some(parts[1].trim().to_string());
                        desc = parts[2].to_string();
                    } else {
                        errors.push(format!(
                            "{id}: [auto] item needs a `command` right after the tag"
                        ));
                        continue;
                    }
                }
                let desc = desc
                    .trim()
                    .trim_start_matches(['—', '-', ':'])
                    .trim()
                    .to_string();
                if desc.is_empty() {
                    errors.push(format!("{id}: describe what this item proves"));
                }
                if items.iter().any(|i| i.id == id) {
                    errors.push(format!("{id}: duplicate id"));
                }
                items.push(Item {
                    id: id.to_string(),
                    kind,
                    cmd,
                    desc,
                });
            }
            _ => {}
        }
    }
    let task = task.trim().to_string();
    if task.is_empty() || task.contains("TODO") {
        errors.insert(
            0,
            "## Task is empty or still has TODO — task description is not clear yet".into(),
        );
    }
    for i in &items {
        if i.desc.contains("TODO") || i.cmd.as_deref().is_some_and(|c| c.contains("TODO")) {
            errors.push(format!(
                "{}: still has TODO — fill it in for this task",
                i.id
            ));
        }
    }
    if items.is_empty() && errors.len() <= 1 {
        errors.push("no DoD items".into());
    }
    Dod {
        task,
        items,
        errors,
    }
}

// ---------- repo state ----------

/// Plan milestones from plan.md, one per line: `- [ ] M1 what (D1, D2)`. `[x]` marks it done;
/// the trailing (D…) list links the DoD items it moves forward. Other lines are free notes.
pub fn parse_plan(text: &str) -> Vec<Value> {
    let is_id = |s: &str, p: char| {
        s.len() > 1 && s.starts_with(p) && s[1..].bytes().all(|b| b.is_ascii_digit())
    };
    text.lines()
        .filter_map(|l| {
            let (mark, rest) = l.trim_start().strip_prefix("- [")?.split_once("] ")?;
            let done = matches!(mark, "x" | "X");
            if mark != " " && !done {
                return None;
            }
            let (id, desc) = rest.trim().split_once(' ')?;
            if !is_id(id, 'M') {
                return None;
            }
            let mut desc = desc.trim().to_string();
            let mut items: Vec<String> = vec![];
            if let Some(open) = desc.rfind('(')
                && desc.ends_with(')')
            {
                let ids: Vec<String> = desc[open + 1..desc.len() - 1]
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .collect();
                if ids.iter().all(|x| is_id(x, 'D')) {
                    items = ids;
                    desc = desc[..open].trim_end().to_string();
                }
            }
            Some(json!({"id": id, "desc": desc, "done": done, "items": items}))
        })
        .collect()
}

/// The nearest folder holding `.surmatch`, skipping surmatch's own home (~/.surmatch: checks, templates).
fn find_root(ctx: &Ctx) -> Option<PathBuf> {
    ctx.cwd
        .ancestors()
        .find(|p| p.join(".surmatch").is_dir() && p.join(".surmatch") != ctx.home)
        .map(Path::to_path_buf)
}

struct Task {
    root: PathBuf,
    dir: PathBuf,
    state: Value,
}

impl Task {
    fn load(ctx: &Ctx) -> Result<Option<Task>, String> {
        let Some(root) = find_root(ctx) else {
            return Ok(None);
        };
        let Ok(name) = fs::read_to_string(root.join(".surmatch/current")) else {
            return Ok(None);
        };
        let dir = root.join(".surmatch").join(name.trim());
        let raw = fs::read_to_string(dir.join("state.json"))
            .map_err(|e| format!("cannot read state for task '{}': {e}", name.trim()))?;
        let state = serde_json::from_str(&raw).map_err(|e| format!("corrupt state.json: {e}"))?;
        Ok(Some(Task { root, dir, state }))
    }
    fn require(ctx: &Ctx) -> Result<Task, String> {
        Task::load(ctx)?.ok_or_else(|| "no active task — run `surmatch init <task>`".into())
    }
    fn stage(&self) -> &str {
        self.state["stage"].as_str().unwrap_or("define")
    }
    fn stage_idx(&self) -> usize {
        STAGES.iter().position(|s| *s == self.stage()).unwrap_or(0)
    }
    fn auto(&self) -> bool {
        self.state["auto"].as_bool().unwrap_or(false)
    }
    fn dod(&self) -> Result<Dod, String> {
        fs::read_to_string(self.dir.join("dod.md"))
            .map(|t| parse_dod(&t))
            .map_err(|e| format!("cannot read dod.md: {e}"))
    }
    fn save(&self) -> Result<(), String> {
        fs::write(
            self.dir.join("state.json"),
            serde_json::to_string_pretty(&self.state).unwrap() + "\n",
        )
        .map_err(|e| e.to_string())
    }
}

fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &to)?;
        } else {
            fs::copy(e.path(), to)?;
        }
    }
    Ok(())
}

// ---------- commands ----------

pub fn run(args: &[String], ctx: &Ctx) -> Out {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let flag = |f: &str| a.contains(&f);
    let opt = |f: &str| {
        a.iter()
            .position(|x| *x == f)
            .and_then(|i| a.get(i + 1))
            .map(|s| s.to_string())
    };
    let r = match a.first().copied() {
        Some("init") => init(
            ctx,
            a.get(1).copied(),
            opt("--from"),
            flag("--auto"),
            flag("--no-template"),
        ),
        Some("status") => status(ctx, flag("--json"), flag("--line")),
        Some("advance") => advance(ctx),
        Some("confirm") => confirm(ctx, flag("--auto"), opt("--allow-passing")),
        Some("gate") => return gate(ctx, &a[1..]),
        Some("verify") => return verify(ctx, flag("--ci")),
        Some("mark") => mark(
            ctx,
            a.get(1).copied(),
            a.get(2).copied(),
            opt("--by"),
            opt("--evidence"),
        ),
        Some("save-template") => save_template(ctx, a.get(1).copied(), flag("--force")),
        Some("templates") => templates(ctx),
        _ => Ok(USAGE.to_string()).and_then(|u| {
            if a.is_empty() || flag("-h") || flag("--help") {
                Ok(u)
            } else {
                Err(format!("unknown command\n{u}"))
            }
        }),
    };
    match r {
        Ok(s) => ok(s),
        Err(e) => fail(1, format!("surmatch: {e}\n")),
    }
}

pub const USAGE: &str = "usage: surmatch <command>
  init <task> [--from <template>|--no-template] [--auto]   start a task at stage 1 (define)
  status [--json | --line]                   show stage, DoD items and blockers
  watch                                      live one-line progress (for a split pane)
  advance                                    stage 1 → 2 once the DoD is complete
  confirm [--auto] [--allow-passing D1,D2]   user confirms DoD + tests → implement (again later: re-lock)
  gate [path | --stdin | --staged]           exit non-zero if editing is not allowed yet
  verify [--ci]                              run [auto] items, report all (exit 1 unless done)
  mark <id> pass|fail [--by agent|user] [--evidence text]
  save-template <name> [--force]             save task as ~/.surmatch/templates/<name>/
  templates                                  list saved templates
";

fn init(
    ctx: &Ctx,
    name: Option<&str>,
    from: Option<String>,
    auto: bool,
    no_template: bool,
) -> Result<String, String> {
    let name = name
        .filter(|n| valid_name(n))
        .ok_or("task name required (letters, digits, - or _)")?;
    // Agents skip `surmatch templates`; autonomous ones must choose, people get a hint below.
    let saved: Vec<String> = match &from {
        Some(_) => vec![],
        None => {
            let mut v: Vec<String> = fs::read_dir(ctx.home.join("templates"))
                .map(|d| {
                    d.flatten()
                        .filter(|e| e.path().is_dir())
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            v.sort();
            v
        }
    };
    if auto && !no_template && !saved.is_empty() {
        return Err(format!(
            "saved templates exist:\n{}\nA template holds the team's agreed rules: start from the one that fits with `--from <name>`; pass --no-template only if none fits this task",
            saved
                .iter()
                .map(|n| format!("  {}", template_line(ctx, n)))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    let root = find_root(ctx).unwrap_or_else(|| ctx.cwd.clone());
    let dir = root.join(".surmatch").join(name);
    if dir.exists() {
        return Err(format!("task '{name}' already exists"));
    }
    if let Some(t) = &from {
        let src = ctx.home.join("templates").join(t);
        if !valid_name(t) || !src.is_dir() {
            return Err(format!(
                "template '{t}' not found in {}",
                ctx.home.join("templates").display()
            ));
        }
        copy_dir(&src, &dir).map_err(|e| e.to_string())?;
    } else {
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        fs::write(dir.join("dod.md"), dod_skeleton(name)).map_err(|e| e.to_string())?;
        fs::write(
            dir.join("plan.md"),
            format!("# Plan: {name}\n\nOne milestone per line, ticked [x] as it finishes, with the DoD items it moves forward:\n<!-- - [ ] M1 what gets built (D1, D2) -->\n"),
        )
        .map_err(|e| e.to_string())?;
        fs::write(
            dir.join("context.md"),
            format!(
                "# Context: {name}\n\n## Background\n\n- CI:\n- Conventions:\n- Environment:\n- Dependencies:\n- People:\n- Data and risk:\n\n## Requirements\n\nOne line per answer from the grill, in the user's words, like `- R1: Dates are DD.MM.YYYY`. Each must be named by the DoD item that proves it.\n\n## Notes\n\nKnowledge, decisions and gotchas worth reusing.\n"
            ),
        )
        .map_err(|e| e.to_string())?;
    }
    let mut state =
        json!({"task": name, "stage": "define", "auto": auto, "template": from, "results": {}});
    if from.is_some() {
        // Remember the template's items: they are the team's agreed rules, checked at confirm.
        let text = fs::read_to_string(dir.join("dod.md")).unwrap_or_default();
        state["template_items"] = json!(
            parse_dod(&text)
                .items
                .iter()
                .map(|i| format!("{} {}", i.id, i.kind))
                .collect::<Vec<_>>()
        );
    }
    fs::write(
        dir.join("state.json"),
        serde_json::to_string_pretty(&state).unwrap() + "\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(root.join(".surmatch/current"), name).map_err(|e| e.to_string())?;
    let hint = if saved.is_empty() || no_template {
        String::new()
    } else {
        format!(
            "Saved templates: {}. If one fits this task, it holds the team's agreed rules: run `rm -r .surmatch/{name} && surmatch init {name} --from <template>`.\n",
            saved.join(", ")
        )
    };
    Ok(format!(
        "task '{name}' at stage 1 (define). Edit .surmatch/{name}/dod.md{}, then `surmatch advance`.\n{hint}",
        if from.is_some() {
            " (prefilled from template — re-check it for this task)"
        } else {
            ""
        }
    ))
}

const NEXT: [&str; 5] = [
    "finish the grill and dod.md, then `surmatch advance`",
    "write tests/checks for each item, then ask the user to `surmatch confirm`",
    "implement, then `surmatch verify`",
    "fix failures and settle open items, then `surmatch verify`",
    "done. Optional: `surmatch save-template <name>`",
];

/// One machine-readable snapshot: the source for `status`, `--json`, `--line` and every UI.
fn summary(t: &Task) -> Result<Value, String> {
    let d = t.dod()?;
    let items: Vec<Value> = d
        .items
        .iter()
        .map(|i| {
            let r = &t.state["results"][&i.id];
            let st = if item_passed(t, i) {
                "pass"
            } else if r["status"] == "pass" {
                "awaiting_user"
            } else {
                r["status"].as_str().unwrap_or("pending")
            };
            json!({"id": i.id, "kind": i.kind, "status": st, "desc": i.desc})
        })
        .collect();
    let count = |s: &str| items.iter().filter(|i| i["status"] == s).count();
    let milestones = parse_plan(&fs::read_to_string(t.dir.join("plan.md")).unwrap_or_default());
    let done = milestones.iter().filter(|m| m["done"] == true).count();
    Ok(json!({
        "active": true,
        "task": t.state["task"],
        "stage": t.stage(),
        "stage_num": (t.stage_idx() + 1).min(4),
        "auto": t.auto(),
        "counts": {"total": items.len(), "pass": count("pass"), "fail": count("fail"),
                   "awaiting_user": count("awaiting_user"), "pending": count("pending")},
        "items": items,
        "plan": {"total": milestones.len(), "done": done},
        "milestones": milestones,
        "blockers": d.errors,
        "next": NEXT[t.stage_idx()],
    }))
}

fn status(ctx: &Ctx, json_out: bool, line: bool) -> Result<String, String> {
    let Some(t) = Task::load(ctx)? else {
        if json_out {
            return Ok("{\"active\":false}\n".into());
        }
        if line {
            return Ok(String::new());
        }
        return Err("no active task — run `surmatch init <task>`".into());
    };
    let v = summary(&t)?;
    if json_out {
        return Ok(v.to_string() + "\n");
    }
    let c = &v["counts"];
    if line {
        let mut s = format!(
            "surmatch {} · {}/4 {} · {}/{} pass",
            v["task"].as_str().unwrap_or("?"),
            v["stage_num"],
            v["stage"].as_str().unwrap_or(""),
            c["pass"],
            c["total"]
        );
        let p = &v["plan"];
        if p["total"] != 0 {
            s += &format!(" · ◆ {}/{} milestones", p["done"], p["total"]);
        }
        if c["fail"] != 0 {
            s += &format!(" · {} fail", c["fail"]);
        }
        if c["awaiting_user"] != 0 {
            s += &format!(" · {} need you", c["awaiting_user"]);
        }
        if !d_empty(&v["blockers"]) {
            s += &format!(
                " · {} blockers",
                v["blockers"].as_array().map_or(0, Vec::len)
            );
        }
        return Ok(s + "\n");
    }
    let mut s = format!(
        "task: {}  stage: {} ({}/4){}\n",
        v["task"].as_str().unwrap_or("?"),
        v["stage"].as_str().unwrap_or(""),
        v["stage_num"],
        if t.auto() { "  [auto mode]" } else { "" }
    );
    for m in v["milestones"].as_array().into_iter().flatten() {
        s += &format!(
            "  {} {} {}\n",
            if m["done"] == true { "◆" } else { "◇" },
            m["id"].as_str().unwrap_or(""),
            m["desc"].as_str().unwrap_or("")
        );
    }
    for i in v["items"].as_array().into_iter().flatten() {
        s += &format!(
            "  {} [{}] {} — {}\n",
            i["id"].as_str().unwrap_or(""),
            i["kind"].as_str().unwrap_or(""),
            i["status"].as_str().unwrap_or(""),
            i["desc"].as_str().unwrap_or("")
        );
    }
    for e in v["blockers"].as_array().into_iter().flatten() {
        s += &format!("  ! {}\n", e.as_str().unwrap_or(""));
    }
    Ok(s + "next: " + v["next"].as_str().unwrap_or("") + "\n")
}

fn d_empty(v: &Value) -> bool {
    v.as_array().is_none_or(Vec::is_empty)
}

fn check_dod(t: &Task) -> Result<(), String> {
    let d = t.dod()?;
    if d.errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "DoD is not ready:\n  - {}",
            d.errors.join("\n  - ")
        ))
    }
}

fn advance(ctx: &Ctx) -> Result<String, String> {
    let mut t = Task::require(ctx)?;
    if t.stage() != "define" {
        return Err(format!(
            "advance only moves define → tests (stage is {})",
            t.stage()
        ));
    }
    check_dod(&t)?;
    t.state["stage"] = json!("tests");
    t.save()?;
    Ok("stage 2 (tests): write the tests/checks that prove each DoD item. Only test files and .surmatch/ are editable.\n".into())
}

/// `- R<n>: ...` lines under `## Requirements` in context.md that no DoD item names.
fn uncovered_requirements(dir: &Path) -> Vec<String> {
    let ctx = fs::read_to_string(dir.join("context.md")).unwrap_or_default();
    let dod = fs::read_to_string(dir.join("dod.md")).unwrap_or_default();
    let named: Vec<&str> = dod.split(|c: char| !c.is_ascii_alphanumeric()).collect();
    let mut section = "";
    let mut out = vec![];
    for line in ctx.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            section = h.trim();
        } else if section == "Requirements"
            && let Some(id) = line
                .trim_start()
                .strip_prefix("- ")
                .and_then(|l| l.split(':').next())
            && id.len() > 1
            && id.starts_with('R')
            && id[1..].chars().all(|c| c.is_ascii_digit())
            && !named.contains(&id)
        {
            out.push(id.to_string());
        }
    }
    out
}

fn confirm(ctx: &Ctx, auto: bool, allow: Option<String>) -> Result<String, String> {
    let mut t = Task::require(ctx)?;
    let relock = t.stage_idx() >= 2;
    if t.stage() != "tests" && !relock {
        return Err(format!(
            "confirm needs stage 'tests' (stage is {}) — run `surmatch advance` first",
            t.stage()
        ));
    }
    if auto && !t.auto() {
        return Err("--auto confirm is only allowed for tasks started with `init --auto`; the user must confirm".into());
    }
    check_dod(&t)?;
    let d = t.dod()?;
    let have: Vec<String> = d
        .items
        .iter()
        .map(|i| format!("{} {}", i.id, i.kind))
        .collect();
    let dropped: Vec<&str> = t.state["template_items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|i| !have.iter().any(|h| h == i))
        .collect();
    if !dropped.is_empty() {
        return Err(format!(
            "the DoD dropped or changed items from template '{}': {}. A template holds the team's agreed rules: keep its items (fill in TODOs, add more), or start without --from",
            t.state["template"].as_str().unwrap_or(""),
            dropped.join(", ")
        ));
    }
    let uncovered = uncovered_requirements(&t.dir);
    if !uncovered.is_empty() {
        return Err(format!(
            "requirements in context.md that no DoD item proves: {}. Name each in the DoD item that proves it, like (R1, R3), or add an item for it",
            uncovered.join(", ")
        ));
    }
    if t.auto() && d.items.iter().any(|i| i.kind == "manual") {
        return Err("auto mode cannot have [manual] items — nobody can check them".into());
    }
    if !relock {
        // Red first: a check that already passes proves nothing about the new work.
        let allow: Vec<&str> = allow
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .collect();
        let mut passing = vec![];
        for i in &d.items {
            if let Some(cmd) = &i.cmd
                && run_check(&t.root, cmd)?.0 == 0
                && !allow.contains(&i.id.as_str())
            {
                passing.push(i.id.clone());
            }
        }
        if !passing.is_empty() {
            return Err(format!(
                "these [auto] items already pass before implementation: {0}. A check that passes now cannot show the new work is done: make it fail first. If it is a build or regression check meant to pass already, confirm with --allow-passing {0}",
                passing.join(",")
            ));
        }
        t.state["allowed_passing"] =
            json!(allow.iter().filter(|a| !a.is_empty()).collect::<Vec<_>>());
    }
    t.state["stage"] = json!("implement");
    t.state["confirmed_by"] = json!(if auto { "agent-auto" } else { "user" });
    t.state["locked"] = lock_map(&t);
    t.save()?;
    Ok(if relock {
        "re-confirmed: the DoD, task scripts and tests are locked again in their current form.\n"
            .into()
    } else {
        "confirmed. Stage 3 (implement) — edits are open. The DoD, task scripts and tests are locked: changing them fails verify until the user re-confirms.\n".into()
    })
}

/// FNV-1a 64: cheap tamper evidence for locked files, not a security boundary.
fn fingerprint(p: &Path) -> Option<String> {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in fs::read(p).ok()? {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    Some(format!("{h:016x}"))
}

fn walk(root: &Path, dir: &Path, keep: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if !name.starts_with('.') && !SKIP_DIRS.contains(&name.as_str()) {
                walk(root, &p, keep, out);
            }
        } else if let Ok(rel) = p.strip_prefix(root)
            && keep(rel)
        {
            out.push(rel.to_path_buf());
        }
    }
}

/// What confirm locks: dod.md, the task's scripts/, and every test file in the project.
fn lock_map(t: &Task) -> Value {
    let mut files = vec![];
    walk(&t.root, &t.root, &|rel| is_test_path(rel), &mut files);
    walk(&t.root, &t.dir.join("scripts"), &|_| true, &mut files);
    if let Ok(dod) = t.dir.join("dod.md").strip_prefix(&t.root) {
        files.push(dod.to_path_buf());
    }
    let mut m = serde_json::Map::new();
    for f in files {
        if f.components().any(|c| c.as_os_str() == "__pycache__") {
            continue;
        }
        if let Some(h) = fingerprint(&t.root.join(&f)) {
            m.insert(f.to_string_lossy().replace('\\', "/"), json!(h));
        }
    }
    Value::Object(m)
}

/// Locked files that changed or vanished since confirm. New test files are fine.
fn tampered(t: &Task) -> Vec<String> {
    let Some(locked) = t.state["locked"].as_object() else {
        return vec![]; // confirmed before locking existed
    };
    let mut bad: Vec<String> = locked
        .iter()
        .filter(|(f, h)| fingerprint(&t.root.join(f)).as_deref() != h.as_str())
        .map(|(f, _)| f.clone())
        .collect();
    bad.sort();
    bad
}

fn run_check(root: &Path, cmd: &str) -> Result<(i32, String), String> {
    let o = Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .current_dir(root)
        .output()
        .map_err(|e| e.to_string())?;
    let mut tail =
        String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr);
    if tail.len() > 400 {
        tail = tail[tail.ceil_char_boundary(tail.len() - 400)..].to_string();
    }
    Ok((o.status.code().unwrap_or(-1), tail.trim().to_string()))
}

fn is_test_path(rel: &Path) -> bool {
    let name = rel.file_name().and_then(|n| n.to_str()).unwrap_or("");
    rel.components()
        .any(|c| TEST_DIRS.contains(&c.as_os_str().to_str().unwrap_or("")))
        || name.starts_with("test_")
        || name.contains("_test.")
        || name.contains(".test.")
        || name.contains(".spec.")
}

/// None = allowed. Some(reason) = blocked.
fn gate_path(t: &Task, path: &str) -> Option<String> {
    if t.stage_idx() >= 2 {
        return None;
    }
    let p = Path::new(path);
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        t.root.join(p)
    };
    let canon_root = t.root.canonicalize().unwrap_or_else(|_| t.root.clone());
    let rel = abs
        .strip_prefix(&t.root)
        .or_else(|_| abs.strip_prefix(&canon_root))
        .ok()?; // outside project: not ours to gate
    if rel.starts_with(".surmatch") || (t.stage() == "tests" && is_test_path(rel)) {
        return None;
    }
    Some(format!(
        "surmatch gate: '{}' is blocked at stage '{}'. Finish the DoD (stage 1) and tests (stage 2) and get the user's `surmatch confirm` before implementing.",
        rel.display(),
        t.stage()
    ))
}

fn gate(ctx: &Ctx, a: &[&str]) -> Out {
    let t = match Task::load(ctx) {
        Ok(Some(t)) => t,
        Ok(None) => return ok(""), // no active task: plugin stays out of the way
        Err(e) => return fail(1, format!("surmatch: {e}\n")),
    };
    match a.first().copied() {
        Some("--stdin") => {
            // Agent hook payload (Claude Code PreToolUse / Gemini BeforeTool / OpenCode): exit 2 blocks.
            let v: Value = serde_json::from_str(&ctx.stdin).unwrap_or(Value::Null);
            let input = &v["tool_input"];
            if let Some(cmd) = input["command"].as_str() {
                // Agent must not self-confirm on the user's behalf: force a human prompt.
                if !t.auto()
                    && cmd.contains("surmatch")
                    && (cmd.contains("confirm") || cmd.contains("--by user"))
                {
                    let o = json!({"hookSpecificOutput": {"hookEventName": "PreToolUse", "permissionDecision": "ask",
                        "permissionDecisionReason": "surmatch: only the user may confirm the DoD or accept a check"}});
                    return ok(o.to_string());
                }
                return ok("");
            }
            let path = ["file_path", "path", "absolute_path", "notebook_path"]
                .iter()
                .find_map(|k| input[*k].as_str());
            match path.and_then(|p| gate_path(&t, p)) {
                Some(why) => fail(2, why + "\n"),
                None => ok(""),
            }
        }
        Some("--staged") => {
            let o = Command::new("git")
                .args(["diff", "--cached", "--name-only"])
                .current_dir(&t.root)
                .output();
            let Ok(o) = o else {
                return fail(1, "surmatch: git not available\n");
            };
            let blocked: Vec<String> = String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|p| gate_path(&t, p))
                .collect();
            if blocked.is_empty() {
                ok("")
            } else {
                fail(1, blocked.join("\n") + "\n")
            }
        }
        Some(p) => match gate_path(&t, p) {
            Some(why) => fail(1, why + "\n"),
            None => ok(""),
        },
        None => {
            if t.stage_idx() >= 2 {
                ok("open\n")
            } else {
                fail(1, format!("closed (stage {})\n", t.stage()))
            }
        }
    }
}

fn item_passed(t: &Task, i: &Item) -> bool {
    let r = &t.state["results"][&i.id];
    r["status"] == "pass"
        && (i.kind == "auto" || r["by"] == "user" || (i.kind == "judge" && t.auto()))
}

fn verify(ctx: &Ctx, ci: bool) -> Out {
    let r = (|| -> Result<Out, String> {
        let mut t = Task::require(ctx)?;
        if t.stage_idx() < 2 {
            return Err(format!(
                "not confirmed yet (stage {}) — DoD and tests come first",
                t.stage()
            ));
        }
        let changed = tampered(&t);
        if !changed.is_empty() {
            return Err(format!(
                "changed since the user confirmed: {}. The DoD, task scripts and tests are locked so the goal cannot move. Restore them, or show the user the change and have them run `surmatch confirm` to re-lock",
                changed.join(", ")
            ));
        }
        check_dod(&t)?;
        let d = t.dod()?;
        let mut lines = Vec::new();
        for i in &d.items {
            if let Some(cmd) = &i.cmd {
                let (code, tail) = run_check(&t.root, cmd)?;
                t.state["results"][&i.id] = json!({"status": if code == 0 {"pass"} else {"fail"}, "by": "auto", "evidence": format!("exit {code}: {tail}")});
            }
        }
        let mut all = true;
        for i in &d.items {
            let pass = item_passed(&t, i);
            all &= pass;
            let r = &t.state["results"][&i.id];
            let st = if pass {
                "PASS".to_string()
            } else if r["status"] == "pass" {
                "AWAITING USER".into()
            } else {
                r["status"].as_str().unwrap_or("pending").to_uppercase()
            };
            lines.push(json!({"id": i.id, "kind": i.kind, "status": st, "desc": i.desc, "evidence": r["evidence"]}));
        }
        t.state["stage"] = json!(if all { "done" } else { "verify" });
        t.save()?;
        let out = if ci {
            json!({"task": t.state["task"], "done": all, "items": lines}).to_string() + "\n"
        } else {
            let mut s: String = lines
                .iter()
                .map(|l| {
                    format!(
                        "  {} [{}] {} — {}\n",
                        l["id"].as_str().unwrap(),
                        l["kind"].as_str().unwrap(),
                        l["status"].as_str().unwrap(),
                        l["desc"].as_str().unwrap()
                    )
                })
                .collect();
            s += if all {
                "DoD met. Stage: done.\n"
            } else {
                "DoD not met. Fix failures; [judge] items: `surmatch mark <id> pass --evidence ...`, then the user accepts with `--by user`.\n"
            };
            s
        };
        Ok(Out {
            code: if all { 0 } else { 1 },
            out,
            err: String::new(),
        })
    })();
    r.unwrap_or_else(|e| fail(1, format!("surmatch: {e}\n")))
}

fn mark(
    ctx: &Ctx,
    id: Option<&str>,
    verdict: Option<&str>,
    by: Option<String>,
    evidence: Option<String>,
) -> Result<String, String> {
    let mut t = Task::require(ctx)?;
    if t.stage_idx() < 2 {
        return Err("nothing to mark before the DoD is confirmed".into());
    }
    let (Some(id), Some(v @ ("pass" | "fail"))) = (id, verdict) else {
        return Err("usage: mark <id> pass|fail [--by agent|user] [--evidence text]".into());
    };
    let by = by.unwrap_or_else(|| "agent".into());
    if by != "agent" && by != "user" {
        return Err("--by must be agent or user".into());
    }
    let d = t.dod()?;
    let item = d
        .items
        .iter()
        .find(|i| i.id == id)
        .ok_or(format!("no DoD item '{id}'"))?;
    if item.kind == "auto" {
        return Err(format!(
            "{id} is [auto]; its result comes from `surmatch verify`"
        ));
    }
    if item.kind == "manual" && by != "user" {
        return Err(format!(
            "{id} is [manual]; only the user can mark it (--by user)"
        ));
    }
    if by == "agent" && evidence.as_deref().unwrap_or("").trim().is_empty() {
        return Err("agent judgments need --evidence".into());
    }
    let prev = t.state["results"][id]["evidence"].clone();
    t.state["results"][id] =
        json!({"status": v, "by": by, "evidence": evidence.map(Value::from).unwrap_or(prev)});
    t.save()?;
    Ok(format!(
        "{id}: {v} (by {by}). Run `surmatch verify` to re-check the DoD.\n"
    ))
}

fn save_template(ctx: &Ctx, name: Option<&str>, force: bool) -> Result<String, String> {
    let name = name
        .filter(|n| valid_name(n))
        .ok_or("template name required (letters, digits, - or _)")?;
    let t = Task::require(ctx)?;
    if t.stage_idx() < 2 {
        return Err("only a confirmed DoD can become a template — finish stages 1–2 first".into());
    }
    let dst = ctx.home.join("templates").join(name);
    if dst.exists() {
        if !force {
            return Err(format!(
                "template '{name}' exists — use --force to overwrite"
            ));
        }
        fs::remove_dir_all(&dst).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&dst).map_err(|e| e.to_string())?;
    let dod = fs::read_to_string(t.dir.join("dod.md")).map_err(|e| e.to_string())?;
    fs::write(dst.join("dod.md"), dod.replace("- [x]", "- [ ]")).map_err(|e| e.to_string())?;
    let mut saved = vec!["dod.md"];
    for extra in ["context.md", "scripts", "skills"] {
        let src = t.dir.join(extra);
        if src.is_dir() {
            copy_dir(&src, &dst.join(extra)).map_err(|e| e.to_string())?;
        } else if src.is_file() {
            fs::copy(&src, dst.join(extra)).map_err(|e| e.to_string())?;
        } else {
            continue;
        }
        saved.push(extra);
    }
    Ok(format!(
        "saved template '{name}' ({}) to {}\n",
        saved.join(", "),
        dst.display()
    ))
}

fn templates(ctx: &Ctx) -> Result<String, String> {
    let mut names: Vec<String> = fs::read_dir(ctx.home.join("templates"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_dir())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    Ok(if names.is_empty() {
        "no templates yet — `surmatch save-template <name>` after a confirmed task\n".into()
    } else {
        names
            .iter()
            .map(|n| template_line(ctx, n))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    })
}

/// `name — <the template's task, first sentence>`: enough to tell whether it fits.
fn template_line(ctx: &Ctx, name: &str) -> String {
    let text = fs::read_to_string(ctx.home.join("templates").join(name).join("dod.md"))
        .unwrap_or_default();
    let task = parse_dod(&text).task;
    let first = task
        .split(". ")
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches('.');
    if first.is_empty() {
        name.to_string()
    } else {
        format!("{name} — {first}")
    }
}
