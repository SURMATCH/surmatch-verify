"""Document checks for [auto] DoD items. Prints path:line: problem, exit 1 if any.

  check_docs.py spacing FILE...              trailing spaces, tabs, double blank lines,
                                             final newline, blank lines around headings, '#Title'
  check_docs.py template TEMPLATE FILE...    every heading of TEMPLATE appears in FILE, same
                                             order and level (`*` in a template heading = wildcard)
  check_docs.py links FILE... [--external]   relative links/images exist, #anchors exist,
                                             [text][ref] refs are defined; --external also
                                             checks http(s) URLs respond < 400
"""
import fnmatch
import re
import sys
import urllib.error
import urllib.request
from pathlib import Path

HEADING = re.compile(r"^(#{1,6})(\s*)(.*?)\s*#*\s*$")
INLINE_LINK = re.compile(r"!?\[[^\]]*\]\(\s*<?([^)\s>]+)>?(?:\s+\"[^\"]*\")?\s*\)")
REF_USE = re.compile(r"\[([^\]]+)\]\[([^\]]*)\]")
REF_DEF = re.compile(r"^\s{0,3}\[([^\]]+)\]:\s*<?(\S+?)>?(?:\s|$)")


def prose_lines(text):
    """(lineno, line) outside fenced code blocks, with inline code removed."""
    fence = None
    for n, line in enumerate(text.splitlines(), 1):
        m = re.match(r"^\s*(```|~~~)", line)
        if m:
            fence = None if fence == m.group(1) else (fence or m.group(1))
            continue
        if fence is None:
            yield n, re.sub(r"`[^`]*`", "``", line)


def headings(text):
    out = []
    for n, line in prose_lines(text):
        m = HEADING.match(line)
        if m and (m.group(2) or not m.group(3)):
            out.append((n, len(m.group(1)), m.group(3)))
    return out


def slug(title):
    s = re.sub(r"[^\w\- ]", "", title.strip().lower())
    return s.replace(" ", "-")


def anchors(text):
    seen, out = {}, set()
    for _, _, title in headings(text):
        base = slug(title)
        k = seen.get(base, 0)
        out.add(base if k == 0 else f"{base}-{k}")
        seen[base] = k + 1
    return out


def check_spacing(path, text):
    issues = []
    lines = text.split("\n")
    fence = None
    blank_run = 0
    for i, line in enumerate(lines, 1):
        if re.match(r"^\s*(```|~~~)", line):
            fence = None if fence == line.strip()[:3] else (fence or line.strip()[:3])
        if fence is None and line != line.rstrip(" \t") and i < len(lines):
            issues.append((i, "trailing whitespace"))
        if "\t" in line and fence is None:
            issues.append((i, "tab character (use spaces)"))
        blank_run = blank_run + 1 if not line.strip() else 0
        if blank_run == 2 and fence is None and i < len(lines):
            issues.append((i, "more than one blank line"))
        if fence is None and re.match(r"^#{1,6}[^#\s]", line):
            issues.append((i, "heading needs a space after #"))
    for n, _, _ in headings(text):
        if n > 1 and lines[n - 2].strip():
            issues.append((n, "blank line needed before heading"))
        if n < len(lines) and lines[n].strip():
            issues.append((n, "blank line needed after heading"))
    if text and not text.endswith("\n"):
        issues.append((len(lines), "missing final newline"))
    if text.endswith("\n\n"):
        issues.append((len(lines) - 1, "extra blank lines at end of file"))
    return issues


def check_template(template_text, text):
    want = [(lvl, t) for _, lvl, t in headings(template_text)]
    have = [(n, lvl, t) for n, lvl, t in headings(text)]
    issues, pos = [], 0
    for lvl, pat in want:
        for j in range(pos, len(have)):
            if have[j][1] == lvl and fnmatch.fnmatchcase(have[j][2].lower(), pat.lower()):
                pos = j + 1
                break
        else:
            issues.append((0, f"missing or out-of-order section: {'#' * lvl} {pat}"))
    return issues


def url_ok(url, timeout=10):
    req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": "surmatch-check-docs"})
    for method in ("HEAD", "GET"):
        req.method = method
        try:
            with urllib.request.urlopen(req, timeout=timeout) as r:
                return r.status < 400, str(r.status)
        except urllib.error.HTTPError as e:
            if method == "GET" or e.code not in (403, 405, 501):
                return False, f"HTTP {e.code}"
        except (urllib.error.URLError, OSError) as e:
            return False, str(getattr(e, "reason", e))
    return False, "unreachable"  # pragma: no cover


def check_links(path, text, external=False, cache=None):
    cache = {} if cache is None else cache
    issues = []
    defs = {}
    targets = []
    for n, line in prose_lines(text):
        d = REF_DEF.match(line)
        if d:
            defs[d.group(1).lower()] = d.group(2)
            targets.append((n, d.group(2)))
            continue
        targets += [(n, t) for t in INLINE_LINK.findall(line)]
        for label, ref in REF_USE.findall(line):
            key = (ref or label).lower()
            targets.append((n, ("ref", key)))
    for n, t in targets:
        if isinstance(t, tuple):
            if t[1] not in defs:
                issues.append((n, f"undefined reference [{t[1]}]"))
            continue
        if t.startswith(("http://", "https://")):
            if external:
                if t not in cache:
                    cache[t] = url_ok(t)
                ok, why = cache[t]
                if not ok:
                    issues.append((n, f"broken link {t} ({why})"))
            continue
        if re.match(r"^[a-z][a-z0-9+.-]*:", t, re.I):  # mailto:, tel:, ...
            continue
        file_part, _, frag = t.partition("#")
        target = (path.parent / file_part).resolve() if file_part else path
        if not target.exists():
            issues.append((n, f"missing file {file_part}"))
            continue
        if frag and target.suffix.lower() in (".md", ".markdown") and frag.lower() not in anchors(target.read_text()):
            issues.append((n, f"missing anchor #{frag} in {target.name}"))
    return issues


def main(argv):
    if len(argv) < 2 or argv[0] not in ("spacing", "template", "links"):
        print(__doc__)
        return 2
    cmd, args = argv[0], argv[1:]
    external = "--external" in args
    args = [a for a in args if a != "--external"]
    tpl = None
    if cmd == "template":
        if len(args) < 2:
            print(__doc__)
            return 2
        tpl = Path(args.pop(0)).read_text()
    total, cache = 0, {}
    for f in args:
        p = Path(f)
        try:
            text = p.read_text()
        except OSError as e:
            print(f"{f}: cannot read: {e}")
            total += 1
            continue
        if cmd == "spacing":
            issues = check_spacing(p, text)
        elif cmd == "template":
            issues = check_template(tpl, text)
        else:
            issues = check_links(p, text, external, cache)
        for n, msg in issues:
            print(f"{f}:{n}: {msg}")
        total += len(issues)
    print(f"{cmd}: {len(args)} file(s), {total} problem(s)")
    return 1 if total else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
