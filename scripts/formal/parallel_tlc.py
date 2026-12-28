# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Run the existing TLC tiers concurrently and stage a verified local record."""

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time
import uuid

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "checks"))
import gate_resources
import run_count_gate as gate


def schedule(listed, weights, count):
    """Match run-tlc.sh under LC_ALL=C. The actual row order must agree."""
    if count not in (1, 2, 3):
        raise ValueError("invalid number of safety shards")
    safety = listed["safety"]
    loads = [0] * count
    owner = {}
    for cfg in sorted(safety, key=lambda name: (-weights.get(name, 0), name)):
        slot = loads.index(min(loads))
        loads[slot] += weights.get(cfg, 0)
        owner[cfg] = slot
    parts = {f"safety-{i + 1}": [cfg for cfg in safety if owner[cfg] == i] for i in range(count)}
    parts["liveness"] = listed["liveness"]
    if set(listed) != {"safety", "liveness"} or not all(parts.values()):
        raise ValueError("the plan needs both complete tiers and nonempty shards")
    return parts


def costs(root):
    return {row["cfg"]: int(row["seconds"])
            for run in gate.load(root).values() for row in run["rows"]}


def plan(listed, weights, count, defer):
    parts = schedule(listed, weights, count)
    durations = []
    for name, members in parts.items():
        durations.append(sum(weights.get(cfg, 0) for cfg in members))
        missing = sum(cfg not in weights for cfg in members)
        print(f"{name}: {len(members)} rows, {durations[-1]}s, {missing} unmeasured")
    estimate = max(durations[:-1]) + durations[-1] if defer else max(durations)
    print(f"Recorded sum {sum(durations)}s, ideal overlap {estimate}s "
          "(excludes setup and contention)")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def base(root):
    return subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=root, text=True).strip()


def stop(children):
    for proc in children:
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
    for proc in children:
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(proc.pid, signal.SIGKILL)
            proc.wait()


def header(session_id, name):
    return f"parallel-tlc: session={session_id} part={name}\n"


def launch(root, folder, parts, workers, session_id):
    running = {}
    windows = {}
    count = len(parts) - int("liveness" in parts)
    try:
        for name in parts:
            path = folder / name
            path.mkdir()
            tier, _, index = name.partition("-")
            shard = f"{index}/{count}" if index else "1/1"
            env = dict(os.environ, TLC_SHARD=shard, TLC_STATES=str(path / "states"),
                       TLC_OUT=str(path / "out"), WORKERS=str(workers), LC_ALL="C")
            print(f"Starting {name} in {path}", flush=True)
            with (path / "runner.log").open("xb") as log:
                log.write(header(session_id, name).encode())
                log.flush()
                windows[name] = [time.time()]
                running[name] = subprocess.Popen(
                    [str(root / gate.RUNNER), tier], cwd=root, env=env, stdout=log,
                    stderr=subprocess.STDOUT, start_new_session=True,
                )
        while running:
            for name, proc in list(running.items()):
                code = proc.poll()
                if code is None:
                    continue
                windows[name].append(time.time())
                print(f"{name} exited {code}", flush=True)
                if code:
                    raise RuntimeError(f"{name} exited {code}, see {folder / name / 'runner.log'}")
                del running[name]
            if running:
                time.sleep(0.1)
    finally:
        stop(running.values())
    return windows


def validate_log(cfg, text, row, window, workers):
    failures = ("\0", "OutOfMemoryError", "Could not create the Java Virtual Machine",
                "TLC threw an unexpected exception", "StackOverflowError")
    if any(error in text for error in failures):
        raise ValueError(f"{cfg}: damaged log or JVM failure")
    if len(gate.TLC_FINISHED.findall(text)) != 1 or len(gate.TLC_STARTED.findall(text)) != 1:
        raise ValueError(f"{cfg}: expected one complete TLC invocation")
    banner = gate.TLC_BANNER.findall(text)
    if len(banner) != 1 or int(banner[0][0]) != workers:
        raise ValueError(f"{cfg}: unexpected TLC banner or worker count")
    start = datetime.datetime.fromisoformat(" ".join(gate.TLC_STARTED.search(text).groups())).timestamp()
    if not window[0] - 1 <= start <= window[1] or start + int(row["seconds"]) > window[1] + gate.CLOCK_SLACK:
        raise ValueError(f"{cfg}: TLC clock outside the captured run")
    if "Model checking completed. No error has been found" in text:
        verdict = "GREEN"
    elif match := re.search(r"Invariant ([A-Za-z][A-Za-z0-9_]*) is violated", text):
        verdict = "RED: " + match[1]
    elif match := re.search(r"^Error.*", text, re.M):
        verdict = "RED: " + match[0]
    else:
        raise ValueError(f"{cfg}: missing TLC verdict")
    if row["mark"].strip() or row["verdict"] != verdict:
        raise ValueError(f"{cfg}: runner verdict disagrees with TLC or carries a failure")
    versions = re.findall(r"^TLC2 Version .*", text, re.M)
    if len(versions) != 1:
        raise ValueError(f"{cfg}: missing or duplicate TLC version")
    return banner[0], versions[0]


def collect(folder, listed, session):
    parts = schedule(listed, session["weights"], session["shards"])
    if (parts != session["parts"] or set(parts) != set(session["windows"])
            or {p.name for p in folder.iterdir() if p.is_dir()} != set(parts)):
        raise ValueError("incomplete or inconsistent partition")
    captures, raw, rows, owners = {}, {}, {}, {}
    banners = set()
    count = session["shards"]
    for name, members in parts.items():
        path = folder / name
        capture = (path / "runner.log").read_text()
        if not capture.startswith(header(session["id"], name)):
            raise ValueError(f"{name}: wrong session or shard")
        captures[name] = capture
        headers = [line for line in capture.splitlines() if line.startswith("run-tlc: shard")]
        expected = []
        if name != "liveness" and count > 1:
            expected = [f"run-tlc: shard {name[-1]}/{count}, {len(members)} of "
                        f"{len(listed['safety'])} configuration(s)"]
        found = gate.matrix_rows(capture)
        if headers != expected or [r["cfg"] for r in found] != members:
            raise ValueError(f"{name}: wrong shard, membership or order")
        if {p.stem + ".cfg" for p in (path / "out").glob("*.log")} != set(members):
            raise ValueError(f"{name}: missing or extra raw log")
        for row in found:
            cfg = row["cfg"]
            if cfg in rows:
                raise ValueError(f"{cfg}: duplicate configuration")
            text = (path / "out" / (cfg[:-4] + ".log")).read_text()
            banners.add(validate_log(cfg, text, row, session["windows"][name], session["workers"]))
            raw[cfg], rows[cfg], owners[cfg] = text, row, name[-1]
    if len(banners) != 1:
        raise ValueError("inconsistent workers, cores, architecture or TLC version")
    layout = "".join(owners[cfg] for cfg in listed["safety"]) if count > 1 else None
    return captures, raw, [rows[cfg] for tier in listed.values() for cfg in tier], layout


def candidate(root, folder, listed, session):
    if base(root) != session["base"] or gate.current_inputs(root) != session["inputs"]:
        raise ValueError("checkout or model inputs changed")
    captures, raw, rows, layout = collect(folder, listed, session)
    command = gate.parallel_command(session["shards"], session["workers"], session["defer_liveness"])
    _, body = gate.compile_record(root, captures, rows, raw_logs=raw, shard_map=layout,
                                  command=command)
    return body


def verify(root, path):
    problems, report = gate.audit(root, publish=True, candidate=path)
    if problems:
        raise ValueError("\n".join(problems))
    return report


def checksum(folder, session):
    """Bind the plan, process times and every byte of output to one invocation."""
    value = hashlib.sha256(json.dumps(session, sort_keys=True).encode())
    for name in sorted(session["parts"]):
        if not re.fullmatch(r"safety-[123]|liveness", name):
            raise ValueError("invalid partition name")
        part = folder / name
        for path in [part / "runner.log", *sorted((part / "out").glob("*.log"))]:
            value.update(path.relative_to(folder).as_posix().encode() + b"\0")
            value.update(digest(path).encode())
    return value.hexdigest()


def trial(root, folder, count, workers, defer=False):
    started = time.monotonic()
    folder.mkdir(mode=0o700, parents=True, exist_ok=False)
    listed, weights = gate.tiers(root), costs(root)
    session = dict(id=uuid.uuid4().hex, base=base(root), inputs=gate.current_inputs(root),
                   previous=digest(root / gate.RECORD), weights=weights, shards=count,
                   parts=schedule(listed, weights, count), workers=workers,
                   jar=digest(Path(os.environ["TLA2TOOLS_JAR"])))
    if not session["inputs"]:
        raise ValueError("a parallel run requires a generated input matrix")
    session["defer_liveness"] = defer
    parts = session["parts"].copy()
    if defer:
        delayed = {"liveness": parts.pop("liveness")}
    session["windows"] = launch(root, folder, parts, workers, session["id"])
    if defer:
        session["windows"].update(launch(root, folder, delayed, workers, session["id"]))
    if digest(Path(os.environ["TLA2TOOLS_JAR"])) != session["jar"]:
        raise ValueError("the TLC jar changed during the run")
    if digest(root / gate.RECORD) != session["previous"]:
        raise ValueError("the scheduling costs changed during the run")
    path = folder / "runs.toml"
    path.write_text(candidate(root, folder, listed, session))
    report = verify(root, path)
    session["wall_seconds"] = round(time.monotonic() - started, 3)
    durations = [f"- {name} took {end - start:.2f} s"
                 for name, (start, end) in session["windows"].items()]
    (folder / "report.md").write_text(
        f"Both tiers and validation took {session['wall_seconds']} s in total. "
        "Configuration time sums individual searches.\n\n"
        + "\n".join(durations) + "\n\n" + report + "\n"
    )
    session["checksum"] = checksum(folder, session)
    (folder / "session.json").write_text(json.dumps(session, indent=2) + "\n")
    print(f"Verified both tiers in {session['wall_seconds']}s. Review {folder / 'report.md'}")


def record(root, folder):
    session = json.loads((folder / "session.json").read_text())
    stamp = session.pop("checksum")
    if checksum(folder, session) != stamp:
        raise ValueError("session or log checksum mismatch")
    body = candidate(root, folder, gate.tiers(root), session)
    if body != (folder / "runs.toml").read_text():
        raise ValueError("candidate differs from the verified logs")
    path = root / gate.RECORD
    with tempfile.TemporaryDirectory(dir=path.parent) as temp:
        staged = Path(temp) / path.name
        staged.write_text(body)
        verify(root, staged)
        if path.read_bytes() == staged.read_bytes():
            print(f"{gate.RECORD} already matches")
            return
        if digest(path) != session["previous"]:
            raise ValueError("the previous record changed since launch")
        staged.replace(path)
    print(f"Recorded both tiers into {gate.RECORD}")


def interrupted(signum, frame):
    raise InterruptedError(f"interrupted by signal {signum}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    action = parser.add_mutually_exclusive_group(required=True)
    action.add_argument("--plan", action="store_true", help="estimate from the previous row times")
    action.add_argument("--output", type=Path, help="run both tiers in a new directory")
    action.add_argument("--record", type=Path, help="recheck and install a completed trial")
    parser.add_argument("--safety-shards", type=int, choices=(1, 2, 3), default=1)
    parser.add_argument("--defer-liveness", action="store_true", help="start liveness after safety")
    parser.add_argument("--workers", type=int, choices=(2, 4, 6),
                        help="workers per JVM (default: two or four based on host limits)")
    args = parser.parse_args()
    os.environ["LC_ALL"] = "C"
    for sig in (signal.SIGHUP, signal.SIGTERM):
        signal.signal(sig, interrupted)
    try:
        if args.record:
            record(gate.ROOT, args.record.resolve())
            return
        concurrent = args.safety_shards + int(not args.defer_liveness)
        workers = args.workers
        if workers is None:
            # Leave two slots free and allow for the 12 GiB liveness heap
            # even if it runs alone after a single safety process.
            workers = 4 if gate_resources.slots() >= max(10, 4 * concurrent + 2) else 2
        print(f"Up to {concurrent} concurrent JVMs, {workers} workers each")
        if args.plan:
            plan(gate.tiers(gate.ROOT), costs(gate.ROOT), args.safety_shards, args.defer_liveness)
        else:
            trial(gate.ROOT, args.output.resolve(), args.safety_shards, workers, args.defer_liveness)
    except (OSError, ValueError, RuntimeError, KeyError, subprocess.CalledProcessError) as exc:
        sys.exit(f"parallel-tlc: {exc}")


if __name__ == "__main__":
    main()
