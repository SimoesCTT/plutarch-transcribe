"""Plutarch command line.

Offline English speech-to-text on your own machine. No account, no
cloud upload of your audio: the model runs locally.

Powered by Phonon, Fermion Research. Phonon Nano weights are under the
Fermion Community License (see LICENSE-PHONON-NANO.md): free for
personal/research use and for organisations under US$1M revenue and
US$1M funding (commercial use registered once with Fermion); larger
organisations need a commercial licence from Fermion Research.

Free demo: one file at a time, plain-text transcript, 3 files a day.
Pro (US$9/month): batch transcription, word timestamps, SRT/VTT/JSON
export, no daily limit. Unlock with the monthly code emailed after
payment:  plutarch unlock CODE
"""

import argparse
import json
import sys
from datetime import date
from pathlib import Path

from . import __version__
from . import pro as pro_mod

FREE_FILES_PER_DAY = 3
AUDIO_SUFFIXES = {".wav", ".mp3", ".m4a", ".flac", ".ogg", ".opus", ".aac", ".wma", ".mp4", ".mov", ".mkv", ".webm"}


def _usage_path() -> Path:
    return pro_mod._state_dir() / "usage.json"


def free_files_used_today(today=None) -> int:
    today = (today or date.today()).isoformat()
    path = _usage_path()
    if path.exists():
        try:
            data = json.loads(path.read_text())
        except (ValueError, OSError):
            return 0
        if data.get("date") == today:
            return int(data.get("files", 0))
    return 0


def _record_free_file(today=None) -> None:
    today = (today or date.today()).isoformat()
    used = free_files_used_today()
    _usage_path().write_text(json.dumps({"date": today, "files": used + 1}))


def load_engine():
    try:
        import fermion
    except ImportError:
        raise SystemExit(
            "The Phonon Nano runtime is not installed.\n"
            "Install it with:  pip install -U fermion-research\n"
            "Then run plutarch again. The 8.4 MB model weights are "
            "fetched and checksum-verified on first use.\n"
            "No install handy? Try the browser demo (runs on your device): "
            "https://www.fermionresearch.com/research/phonon-nano/"
        )
    return fermion.load_speech("phonon-nano")


def transcribe_one(engine, path: Path, fast: bool, detailed: bool):
    if detailed:
        result = engine.transcribe_detailed(str(path), timestamps=True)
        return {
            "file": str(path),
            "text": getattr(result, "text", None) or " ".join(w["text"] for w in result.words),
            "words": result.words,
            "segments": result.segments,
        }
    text, seconds, audio_seconds = engine.transcribe(str(path), fast=fast)
    return {"file": str(path), "text": text, "decode_seconds": seconds, "audio_seconds": audio_seconds}


def _stamp(seconds: float, comma: bool) -> str:
    ms = int(round(seconds * 1000))
    h, ms = divmod(ms, 3600000)
    m, ms = divmod(ms, 60000)
    s, ms = divmod(ms, 1000)
    sep = "," if comma else "."
    return f"{h:02d}:{m:02d}:{s:02d}{sep}{ms:03d}"


def render(result: dict, fmt: str) -> str:
    if fmt == "txt":
        return result["text"].strip() + "\n"
    if fmt == "json":
        return json.dumps(result, indent=2) + "\n"
    segments = result.get("segments") or []
    if fmt == "srt":
        blocks = []
        for i, seg in enumerate(segments, 1):
            blocks.append(f"{i}\n{_stamp(seg['start'], True)} --> {_stamp(seg['end'], True)}\n{seg['text'].strip()}\n")
        return "\n".join(blocks)
    if fmt == "vtt":
        blocks = ["WEBVTT\n"]
        for seg in segments:
            blocks.append(f"{_stamp(seg['start'], False)} --> {_stamp(seg['end'], False)}\n{seg['text'].strip()}\n")
        return "\n".join(blocks)
    raise ValueError(f"unknown format {fmt}")


def collect_inputs(paths) -> list:
    files = []
    for raw in paths:
        p = Path(raw)
        if p.is_dir():
            files.extend(sorted(f for f in p.iterdir() if f.suffix.lower() in AUDIO_SUFFIXES))
        elif p.exists():
            files.append(p)
        else:
            raise SystemExit(f"No such file: {raw}")
    return files


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        prog="plutarch",
        description="Offline English speech-to-text. Powered by Phonon, Fermion Research.",
    )
    parser.add_argument("--version", action="version", version=f"plutarch {__version__}")
    sub = parser.add_subparsers(dest="command")

    t = sub.add_parser("transcribe", help="transcribe audio file(s)")
    t.add_argument("inputs", nargs="+", help="audio file, or (Pro) several files / a folder")
    t.add_argument("--fast", action="store_true", help="greedy decoding, faster, slightly less accurate")
    t.add_argument("--format", choices=["txt", "srt", "vtt", "json"], default="txt",
                   help="output format; srt/vtt/json with timestamps are Pro")
    t.add_argument("--timestamps", action="store_true", help="word timestamps (Pro)")
    t.add_argument("-o", "--output", help="write transcript to this file (single input)")
    t.add_argument("--output-dir", help="write one transcript per input into this folder (Pro batch)")

    u = sub.add_parser("unlock", help="unlock Pro with the monthly code emailed after payment")
    u.add_argument("code")

    sub.add_parser("status", help="show free/Pro status")

    args = parser.parse_args(argv)

    if args.command == "unlock":
        try:
            month = pro_mod.unlock(args.code)
        except ValueError as exc:
            print(str(exc), file=sys.stderr)
            return 2
        print(f"Plutarch Pro unlocked through the end of {month}. Thank you.")
        return 0

    if args.command == "status":
        month = pro_mod.pro_month()
        if month:
            print(f"Pro: unlocked through the end of {month}.")
        else:
            used = free_files_used_today()
            print(f"Free demo: {used}/{FREE_FILES_PER_DAY} files used today. "
                  f"Pro is {pro_mod.PRO_PRICE} (batch, timestamps, SRT/VTT/JSON, no daily limit).")
            print(pro_mod.upsell("Pro"))
        print("Powered by Phonon, Fermion Research.")
        return 0

    if args.command != "transcribe":
        parser.print_help()
        return 0

    files = collect_inputs(args.inputs)
    if not files:
        print("No audio files found.", file=sys.stderr)
        return 2

    is_pro = pro_mod.is_pro()
    detailed = args.timestamps or args.format in ("srt", "vtt", "json")

    if not is_pro:
        if len(files) > 1 or args.output_dir:
            print(pro_mod.upsell("Batch transcription"), file=sys.stderr)
            return 3
        if detailed:
            print(pro_mod.upsell("Timestamps and SRT/VTT/JSON export"), file=sys.stderr)
            return 3
        if free_files_used_today() >= FREE_FILES_PER_DAY:
            print(f"Free demo limit reached: {FREE_FILES_PER_DAY} files a day.", file=sys.stderr)
            print(pro_mod.upsell("Unlimited transcription"), file=sys.stderr)
            return 3

    engine = load_engine()
    out_dir = Path(args.output_dir) if args.output_dir else None
    if out_dir:
        out_dir.mkdir(parents=True, exist_ok=True)

    for path in files:
        result = transcribe_one(engine, path, fast=args.fast, detailed=detailed)
        rendered = render(result, args.format)
        if out_dir:
            dest = out_dir / (path.stem + "." + args.format)
            dest.write_text(rendered)
            print(f"{path} -> {dest}", file=sys.stderr)
        elif args.output:
            Path(args.output).write_text(rendered)
            print(f"Wrote {args.output}", file=sys.stderr)
        else:
            sys.stdout.write(rendered)
        if not is_pro:
            _record_free_file()

    print("Powered by Phonon, Fermion Research.", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
