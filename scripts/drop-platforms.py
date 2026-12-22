#!/usr/bin/env python3
"""Delete the other platforms' folders from the macOS-only fork.

    scripts/drop-platforms.py            delete the listed paths (run after `git merge --no-commit`)
    scripts/drop-platforms.py --check    fail if a listed path came back, or if Rust embeds a missing file

The list is scripts/platform-paths.txt. During a merge the script first names
files upstream moved from a kept folder into a deleted one: they would vanish
with it, the fork's edits included, so a person decides on each.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIST = ROOT / "scripts" / "platform-paths.txt"
EMBED = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"')


def git(*args):
    done = subprocess.run(["git", "-c", "core.quotepath=false", "-C", str(ROOT), *args], capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"git {args[0]}: {done.stderr.strip()}")
    return done.stdout


def listed():
    drop, keep = [], set()
    for line in LIST.read_text().splitlines():
        line = line.split("#")[0].strip()
        if line.startswith("keep "):
            keep.add(line[5:].strip())
        elif line:
            drop.append(line)
    return drop, keep


def dropped(path, drop, keep):
    hit = any(path.startswith(p) if p.endswith("/") else path == p for p in drop)
    return hit and path not in keep


def moved_in(drop, keep):
    """Files upstream moved from a kept path into a dropped one in this merge."""
    if not Path(git("rev-parse", "--git-path", "MERGE_HEAD").strip()).is_file():
        return []
    base = git("merge-base", "HEAD", "MERGE_HEAD").strip()
    rows = git("diff", "-M", "--name-status", "--diff-filter=R", base, "MERGE_HEAD").splitlines()
    pairs = [row.split("\t")[1:] for row in rows]
    return [(a, b) for a, b in pairs if not dropped(a, drop, keep) and dropped(b, drop, keep)]


def missing_embeds():
    missing = []
    for name in git("ls-files", "*.rs").splitlines():
        path = ROOT / name
        if not path.is_file():
            continue
        for target in EMBED.findall(path.read_text(errors="replace")):
            if not (path.parent / target).exists():
                missing.append(f"{name}: {target}")
    return missing


def main():
    drop, keep = listed()
    files = sorted({f for f in git("ls-files").splitlines() if dropped(f, drop, keep)})
    if "--check" in sys.argv[1:]:
        # A path git still tracks but the tree no longer has is a removal not yet committed.
        back = [f for f in files if (ROOT / f).exists()]
        problems = [f"back in the tree: {f}" for f in back[:20]]
        if len(back) > 20:
            problems.append(f"... and {len(back) - 20} more")
        problems += [f"embeds a missing file: {m}" for m in missing_embeds()]
        if problems:
            sys.exit("\n".join(["drop-platforms:", *problems, "Run scripts/drop-platforms.py"]))
        print("drop-platforms: clean")
        return
    if len(sys.argv) > 1:
        sys.exit(__doc__)
    moved = moved_in(drop, keep)
    for start in range(0, len(files), 200):
        git("rm", "-f", "-q", "--", *files[start : start + 200])
    print(f"drop-platforms: deleted {len(files)} files")
    if moved:
        print("Upstream moved these out of kept folders; check that nothing is needed:")
        for old, new in moved:
            print(f"  {old} -> {new}")
        sys.exit(2)


main()
