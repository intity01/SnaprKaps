"""SNAPR-015: record real moving content and measure stutter with ffprobe/ffmpeg.

Shows tasks/luma_clock.html full-screen in a separate Edge instance (own temporary profile): the
whole page is one grey level set from the requestAnimationFrame time in steps of 1/144 s, so the
brightness of each recorded frame says when it was really drawn. Runs the ignored `stutter_bench` test to record that area, then:

  jitter_p95_ms  95th percentile of how far the time between two captured frames is from the
                 average step (in clock steps of 1/144 s, shown as ms). Even capture gives at most
                 one clock step (~7 ms); uneven capture (stutter) gives more
  judder_p99_ms  |capture time - show time| after a straight-line fit (information only: it also
                 picks up the player's own clock drift)
  dup_ratio      share of frames that captured the same moment as the frame before
  gap_p99_ms     99th percentile of the time between shown frames
  speed_error    |file duration / wall time recorded - 1|  (plays too fast or too slow)
  cpu_core_pct   CPU used while recording, as % of one core (so a fix cannot just spin)

usage: python tasks/measure_recording.py --format mp4 --fps 30 [--w 1920 --h 1080] [--secs 8]
         [--max-dup 0.02] [--max-speed-error 0.02] [--pause-ms 1500] [--json out.json] [--keep]
Exit 1 with "stutter" or "speed" in the output when a limit is broken. `--fake-dup N` makes every
Nth frame a duplicate in the analysis, as a negative control for the checker itself.
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time


def run(cmd, env=None, timeout=600):
    return subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=timeout)


def frame_times(path):
    out = run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
               "frame=best_effort_timestamp_time,duration_time", "-of", "json", path]).stdout
    frames = json.loads(out or "{}").get("frames", [])
    ts = [float(f["best_effort_timestamp_time"]) for f in frames
          if f.get("best_effort_timestamp_time") not in (None, "N/A")]
    durs = [float(f.get("duration_time") or 0) for f in frames]
    return ts, durs


CLOCK_HZ, CLOCK_STEPS, CLOCK_STEP = 144, 50, 4  # must match tasks/luma_clock.html
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"


def _levels(path, crop):
    out = run(["ffmpeg", "-v", "error", "-i", path, "-map", "0:v:0", "-vf",
               f"crop={crop},signalstats,metadata=print:key=lavfi.signalstats.YAVG:file=-",
               "-f", "null", "-"]).stdout
    vals = [float(l.split("=")[1]) for l in out.splitlines() if "YAVG=" in l]
    return [int(round((v - 16) / CLOCK_STEP)) % CLOCK_STEPS for v in vals]


def clock_ticks(path):
    """Clock tick (0..CLOCK_STEPS-1) read from each frame's mean brightness (top of the page)."""
    return _levels(path, "iw:ih*3/4:0:0")


def paint_count(path):
    """Paint counter from the bottom strip of the page (one step per page repaint)."""
    return _levels(path, "iw:ih/16:0:ih*15/16")


def source_hz(clock, paints):
    """How often the page really repainted: paints counted per clock time passed."""
    steps = sum((b - a) % CLOCK_STEPS for a, b in zip(clock, clock[1:]))
    count = sum((b - a) % CLOCK_STEPS for a, b in zip(paints, paints[1:]))
    return round(count * CLOCK_HZ / steps, 1) if steps else 0.0


def judder(ticks, shown):
    """Capture time (unwrapped clock) against show time, after a least-squares line fit."""
    if len(ticks) < 3 or len(shown) < len(ticks):
        return [], 0, [], 0.0
    cap, total, dups = [0.0], 0, 0
    for a, b in zip(ticks, ticks[1:]):
        d = (b - a) % CLOCK_STEPS
        dups += d == 0
        total += d
        cap.append(total / CLOCK_HZ)
    n = len(cap)
    xs = shown[:n]
    mx, my = sum(xs) / n, sum(cap) / n
    var = sum((x - mx) ** 2 for x in xs) or 1.0
    k = sum((x - mx) * (y - my) for x, y in zip(xs, cap)) / var
    res = sorted(abs((y - my) - k * (x - mx)) * 1000 for x, y in zip(xs, cap))
    adv = [(b - a) % CLOCK_STEPS for a, b in zip(ticks, ticks[1:])]
    mean = sum(adv) / len(adv)
    jit = sorted(abs(d - mean) * 1000 / CLOCK_HZ for d in adv)
    return res, dups, jit, k


def analyze(path, wall_ms, fmt, fake_dup):
    ts, durs = frame_times(path)
    ticks = clock_ticks(path)
    if fake_dup:
        ticks = [ticks[i - 1] if i and i % fake_dup == 0 else t for i, t in enumerate(ticks)]
    shown = ts
    if fmt == "gif":
        shown, acc = [], 0.0
        for d in durs:
            shown.append(acc)
            acc += d
    res, dups, jit, k = judder(ticks, shown)
    gaps = sorted((b - a) * 1000 for a, b in zip(ts, ts[1:]))
    if fmt == "gif":
        # A GIF shows each frame for its own delay; the file's length is the sum of the delays.
        length_s = sum(durs)
        gaps = sorted(d * 1000 for d in durs)
    else:
        length_s = (ts[-1] - ts[0] + (ts[1] - ts[0] if len(ts) > 1 else 0)) if ts else 0
    p99 = gaps[min(len(gaps) - 1, int(len(gaps) * 0.99))] if gaps else 0
    return {
        "frames": len(ticks),
        "jitter_p95_ms": round(jit[min(len(jit) - 1, int(len(jit) * 0.95))], 2) if jit else 999,
        "judder_p99_ms": round(res[min(len(res) - 1, int(len(res) * 0.99))], 2) if res else 999,
        "judder_max_ms": round(res[-1], 2) if res else 999,
        "dup_ratio": round(dups / max(1, len(ticks) - 1), 4),
        "gap_p50_ms": round(gaps[len(gaps) // 2], 2) if gaps else 0,
        "gap_p99_ms": round(p99, 2),
        "length_s": round(length_s, 3),
        "wall_s": round(wall_ms / 1000, 3),
        "speed_error": round(abs(length_s / (wall_ms / 1000) - 1), 4) if wall_ms else 1,
        # The test page's own clock against the file's show times: 1.0 when the file plays at real
        # speed. Independent of the recorder's clock, which speed_error is measured against.
        "clock_speed_error": round(abs(k - 1), 4) if k else 1,
        "source_hz": source_hz(ticks, paint_count(path)),
    }


def synthetic(a):
    """Gauge self-check: no capture, a file whose frame timing is known exactly."""
    if not shutil.which("ffmpeg") or not shutil.which("ffprobe"):
        print("FAIL missing tool: ffmpeg/ffprobe")
        return 2
    out_dir = tempfile.mkdtemp(prefix="snapr-synth-")
    path = os.path.join(out_dir, f"{a.synthetic}.mp4")
    shift = "0" if a.synthetic == "perfect" else "0.014*(2*mod(N,2)-1)"
    lum = f"16+4*mod(floor((T+{shift})*144),50)"
    res = run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", "color=gray:s=320x180:r=30:d=8",
               "-vf", f"format=yuv420p,geq=lum='{lum}':cb=128:cr=128", "-c:v", "libx264", "-qp", "0",
               "-pix_fmt", "yuv420p", path])
    if res.returncode != 0:
        print("FAIL could not make the synthetic file\n" + res.stderr[-1000:])
        return 2
    m = analyze(path, 8000, "mp4", 0)
    shutil.rmtree(out_dir, ignore_errors=True)
    reasons = []
    if m["jitter_p95_ms"] > a.max_jitter_ms:
        reasons.append(f"stutter: frame spacing off by {m['jitter_p95_ms']} ms (p95, limit {a.max_jitter_ms})")
    if m["dup_ratio"] > a.max_dup:
        reasons.append(f"stutter: {m['dup_ratio']:.1%} duplicate frames")
    m.update(synthetic=a.synthetic, ok=not reasons, reasons=reasons)
    print(json.dumps(m))
    for x in reasons:
        print("FAIL", x)
    return 1 if reasons else 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--format", choices=["mp4", "gif"], default="mp4")
    ap.add_argument("--fps", type=int, default=30)
    ap.add_argument("--w", type=int, default=1920)
    ap.add_argument("--h", type=int, default=1080)
    ap.add_argument("--secs", type=int, default=8)
    ap.add_argument("--max-dup", type=float, default=0.02)
    ap.add_argument("--max-jitter-ms", type=float, default=8.0)
    ap.add_argument("--max-speed-error", type=float, default=0.02)
    ap.add_argument("--pause-ms", type=int, default=0,
                    help="pause the recording this long in the middle; the file must leave it out")
    ap.add_argument("--fake-pause-ms", type=int, default=-1,
                    help="check the gauge itself: judge the length as if this pause had been made")
    ap.add_argument("--json")
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--fake-dup", type=int, default=0)
    ap.add_argument("--reference", action="store_true",
                    help="record with ffmpeg gdigrab instead of SnaprKaps (positive control)")
    ap.add_argument("--file", help="analyze this file instead of recording (needs --wall-ms)")
    ap.add_argument("--wall-ms", type=int, default=0)
    ap.add_argument("--synthetic", choices=["perfect", "uneven"],
                    help="check the gauge itself: a made-up 30 fps file of the 144 Hz clock, sampled "
                         "evenly (must pass) or alternately 14 ms early and late (must fail as stutter)")
    a = ap.parse_args()
    if a.synthetic:
        return synthetic(a)
    if not os.path.exists(EDGE):
        print(f"FAIL missing tool: {EDGE}")
        return 2
    for tool in ("ffmpeg", "ffprobe", "cargo"):
        if not shutil.which(tool):
            print(f"FAIL missing tool: {tool}")
            return 2

    if a.file:
        bench = {"path": a.file, "wall_ms": a.wall_ms, "elapsed_ms": a.wall_ms}
    else:
        out_dir = tempfile.mkdtemp(prefix="snapr-bench-")
        page = "file:///" + os.path.abspath(os.path.join(os.path.dirname(__file__), "luma_clock.html")).replace("\\", "/")
        player = subprocess.Popen(
            [EDGE, f"--user-data-dir={os.path.join(out_dir, 'edge')}", "--no-first-run",
             "--no-default-browser-check", "--kiosk", "--edge-kiosk-type=fullscreen", page])
        try:
            time.sleep(2.0)
            env = dict(os.environ, SNAPR_BENCH_DIR=out_dir, SNAPR_BENCH_FORMAT=a.format,
                       SNAPR_BENCH_FPS=str(a.fps), SNAPR_BENCH_SECS=str(a.secs),
                       SNAPR_BENCH_W=str(a.w), SNAPR_BENCH_H=str(a.h),
                       SNAPR_BENCH_PAUSE_MS=str(a.pause_ms))
            if a.reference:
                # Positive control: ffmpeg's own GDI screen capture of the same clock.
                ref = os.path.join(out_dir, "reference.mp4")
                t0 = time.time()
                res = run(["ffmpeg", "-v", "error", "-y", "-f", "gdigrab", "-framerate", str(a.fps),
                           "-offset_x", "0", "-offset_y", "0", "-video_size", f"{a.w}x{a.h}",
                           "-i", "desktop", "-t", str(a.secs), "-c:v", "libx264", "-preset", "ultrafast", "-qp", "0",
                           "-pix_fmt", "yuv420p", ref])
                wall = int((time.time() - t0) * 1000)
                line = "BENCH " + json.dumps({"path": ref, "wall_ms": wall, "elapsed_ms": a.secs * 1000})
            else:
                res = run(["cargo", "test", "--release", "-q", "-p", "snaprkaps-record", "--test",
                           "stutter_bench", "--", "--ignored", "--nocapture"], env=env)
        finally:
            # End only the Edge instance started above (its own profile folder), with its children.
            run(["taskkill", "/PID", str(player.pid), "/T", "/F"])
        if not a.reference:
            line = next((l for l in res.stdout.splitlines() if l.startswith("BENCH ")), None)
        if res.returncode != 0 or not line:
            print("FAIL bench did not run\n" + (res.stdout + res.stderr)[-2000:])
            return 2
        bench = json.loads(line[6:])

    m = analyze(bench["path"], bench["elapsed_ms"], a.format, a.fake_dup)
    m.update(format=a.format, fps=a.fps, size=f"{a.w}x{a.h}")
    if bench.get("cpu_ms") is not None and bench.get("elapsed_ms"):
        # Share of one CPU core used while recording (100 = one core busy all the time).
        m["cpu_core_pct"] = round(100 * bench["cpu_ms"] / bench["elapsed_ms"], 1)
    if bench.get("out_w"):
        # What was actually written: output size, encoder (true = GPU H.264), frames dropped.
        m.update(out_size=f"{bench['out_w']}x{bench['out_h']}", hw_encoder=bench.get("hw"),
                 dropped=bench.get("dropped"))
    reasons = []
    if not a.file and not a.synthetic and m.get("source_hz", 0) < 120:
        # The recorder only samples the page, so it cannot change how often the page painted per
        # unit of the page's own clock: a low rate means the test page stalled (throttled or
        # covered), and this run says nothing about the recorder. Still a failure; run it again.
        m["source_stalled"] = True
        reasons.append(f"source: test page painted at {m.get('source_hz')} Hz, not ~144; "
                       "the run is not valid, run it again with the screen left alone")
    if m["jitter_p95_ms"] > a.max_jitter_ms:
        reasons.append(f"stutter: frame spacing off by {m['jitter_p95_ms']} ms (p95, limit {a.max_jitter_ms})")
    if m["dup_ratio"] > a.max_dup:
        reasons.append(f"stutter: {m['dup_ratio']:.1%} duplicate frames (limit {a.max_dup:.0%})")
    if m["speed_error"] > a.max_speed_error:
        reasons.append(f"speed: length {m['length_s']}s vs recorded {m['wall_s']}s")
    pause_ms = bench.get("pause_ms") or 0
    if pause_ms:
        # The clock fit spans the pause, so judge the length against the bench's own watch
        # instead: first frame to stop, less the pause. Stop is seen within one loop turn.
        judged = pause_ms if a.fake_pause_ms < 0 else a.fake_pause_ms
        expect_s = (bench["stop_ms"] - bench["first_ms"] - judged) / 1000
        lo, hi = expect_s - 0.1, expect_s + 0.15
        m.update(pause_ms=pause_ms, expect_s=round(expect_s, 3))
        if not lo <= m["length_s"] <= hi:
            reasons.append(f"pause: length {m['length_s']}s, expected {lo:.2f}-{hi:.2f}s "
                           f"(first frame to stop, less a {judged} ms pause)")
    elif m["clock_speed_error"] > a.max_speed_error:
        reasons.append(f"speed: the page clock in the file runs {m['clock_speed_error']:.1%} off real time")
    m["ok"], m["reasons"] = not reasons, reasons
    print(json.dumps(m))
    for key in ("jitter_p95_ms", "dup_ratio", "speed_error", "cpu_core_pct"):
        if key in m:
            print(f"{key.upper()}={m[key]}")
    if a.json:
        with open(a.json, "w", encoding="utf-8") as f:
            json.dump(m, f, indent=2)
    if not a.keep and not a.file:
        shutil.rmtree(os.path.dirname(bench["path"]), ignore_errors=True)
    elif not a.file:
        print("kept", bench["path"])
    for r in reasons:
        print("FAIL", r)
    return 1 if reasons else 0


if __name__ == "__main__":
    sys.exit(main())
