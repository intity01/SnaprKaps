"""SNAPR-015: GIF size, quality and speed on a fixed screen-like sequence (tests/gif_bench.rs).

Prints one JSON line and `GIF_KB=<n>` / `GIF_PSNR=<db>` lines for tc.py metrics:
  kb           file size
  psnr_db      ffmpeg PSNR of the decoded GIF against the source frames scaled (area filter) to the
               GIF's size; higher is closer to the original
  speed_error  |GIF play time / (frames / fps) - 1|  (truncated delays make it play fast)
  encode_ms    time to encode the whole sequence (information only)

usage: python tasks/measure_gif.py [--min-psnr 30] [--max-speed-error 0.02] [--max-kb N] [--json out]
Exit 1 with "psnr", "speed" or "size" in the output when a limit is broken.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile


def run(cmd, env=None):
    return subprocess.run(cmd, capture_output=True, text=True, env=env, timeout=900)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--min-psnr", type=float, default=0.0)
    ap.add_argument("--max-speed-error", type=float, default=1.0)
    ap.add_argument("--max-kb", type=float, default=0.0)
    ap.add_argument("--json")
    a = ap.parse_args()
    out_dir = tempfile.mkdtemp(prefix="snapr-gifbench-")
    env = dict(os.environ, SNAPR_BENCH_DIR=out_dir)
    res = run(["cargo", "test", "--release", "-q", "-p", "snaprkaps-record", "--test", "gif_bench",
               "--", "--ignored", "--nocapture"], env=env)
    line = next((l for l in res.stdout.splitlines() if l.startswith("GIFBENCH ")), None)
    if res.returncode != 0 or not line:
        print("FAIL bench did not run\n" + (res.stdout + res.stderr)[-2000:])
        return 2
    b = json.loads(line[9:])
    probe = json.loads(run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries",
                            "stream=width,height:frame=duration_time", "-of", "json", b["gif"]]).stdout)
    gw, gh = probe["streams"][0]["width"], probe["streams"][0]["height"]
    play_s = sum(float(f.get("duration_time") or 0) for f in probe.get("frames", []))
    # Expand the GIF to one picture per source frame (its timing), then compare frame by frame.
    psnr_out = run([
        "ffmpeg", "-v", "info", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", f"{b['w']}x{b['h']}",
        "-r", str(b["fps"]), "-i", b["source"], "-i", b["gif"], "-filter_complex",
        f"[0:v]scale={gw}:{gh}:flags=area,format=rgb24[ref];"
        f"[1:v]fps={b['fps']},format=rgb24[gif];[gif][ref]psnr", "-frames:v", str(b["frames"]),
        "-f", "null", "-"]).stderr
    m = re.search(r"average:([0-9.]+|inf)", psnr_out)
    psnr = float(m.group(1)) if m and m.group(1) != "inf" else (99.0 if m else 0.0)
    want_s = b["frames"] / b["fps"]
    r = {
        "kb": round(os.path.getsize(b["gif"]) / 1024, 1),
        "psnr_db": round(psnr, 2),
        "speed_error": round(abs(play_s / want_s - 1), 4),
        "play_s": round(play_s, 3),
        "size": f"{gw}x{gh}",
        "encode_ms": b["encode_ms"],
    }
    reasons = []
    if a.min_psnr and r["psnr_db"] < a.min_psnr:
        reasons.append(f"psnr {r['psnr_db']} dB below {a.min_psnr}")
    if r["speed_error"] > a.max_speed_error:
        reasons.append(f"speed: plays {r['play_s']}s, should be {want_s:.3f}s")
    if a.max_kb and r["kb"] > a.max_kb:
        reasons.append(f"size {r['kb']} KB above {a.max_kb}")
    r["ok"], r["reasons"] = not reasons, reasons
    print(json.dumps(r))
    print(f"GIF_KB={r['kb']}")
    print(f"GIF_PSNR={r['psnr_db']}")
    if a.json:
        with open(a.json, "w", encoding="utf-8") as f:
            json.dump(r, f, indent=2)
    shutil.rmtree(out_dir, ignore_errors=True)
    for x in reasons:
        print("FAIL", x)
    return 1 if reasons else 0


if __name__ == "__main__":
    sys.exit(main())
