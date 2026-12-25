# Plutarch — speech to text

![Plutarch — golden bust, voice becoming written lines, corn emblem](docs/cover.png)

**Offline English transcription on your own machine. Your audio never leaves your computer.**

Plutarch turns recordings into punctuated, capitalised text locally — meetings,
interviews, lectures, voice notes — with no account and no cloud upload.

Plutarch is a Rust command-line tool — std only, zero dependencies, one
small binary — running an 8.4 MB English speech-recognition model,
smaller than one minute of CD-quality audio.

Landing page: https://simoesctt.github.io/plutarch-transcribe/

## Pricing — pay to use

| | Free demo | Plutarch Pro — US$9/month |
|---|---|---|
| Files | 1 at a time, 3 a day | Batch: many files or a whole folder |
| Output | Plain text | Plain text + word timestamps |
| Subtitle export | — | SRT, VTT and JSON |
| Daily limit | 3 files | None |

Subscribe: **[https://buy.stripe.com/14AdR2dD1e4pdk56LFbbG0y](https://buy.stripe.com/14AdR2dD1e4pdk56LFbbG0y)** (Stripe, US$9/month)
Also on Payhip: **[https://payhip.com/b/GyEZo](https://payhip.com/b/GyEZo)**

After payment you are emailed a monthly unlock code:

```bash
plutarch unlock YOUR-CODE
plutarch status
```

A code unlocks Pro until the end of its month; a fresh code is emailed on
each renewal. Support: amexsimoes@gmail.com. No refunds.

## Install

```bash
git clone https://github.com/SimoesCTT/plutarch-transcribe
cd plutarch-transcribe
cargo install --path .            # builds the Rust binary: plutarch
plutarch setup                    # fetches the speech runtime + 8.4 MB model
```

The 8.4 MB model weights and tokenizer are fetched on first use and
checksum-verified by the runtime. Input: wav, mp3, m4a, flac and other common
audio formats.

No install handy? A browser demo of the underlying model runs on your
device; link in `ATTRIBUTION.md`.

### Platform note (honest)

Launch material put the open runtime kernels on Apple silicon Macs, with
Linux/Windows/Nvidia/phones via a separate SDK. Newer runtime releases
ship Linux and Windows builds and state the speech models run on any CPU.
Plutarch itself is a native Rust binary and runs wherever the runtime
does; if the runtime cannot run on your machine, Plutarch says so
plainly instead of failing silently.

## Use

```bash
# Free demo: one file, plain text
plutarch transcribe meeting.m4a
plutarch transcribe meeting.m4a -o meeting.txt
plutarch transcribe meeting.m4a --fast        # greedy, faster

# Pro: subtitles with timestamps
plutarch transcribe lecture.mp3 --format srt -o lecture.srt
plutarch transcribe lecture.mp3 --format vtt -o lecture.vtt
plutarch transcribe lecture.mp3 --timestamps --format json -o lecture.json

# Pro: a whole folder at once
plutarch transcribe recordings/ --format srt --output-dir subtitles/
```

## Benchmarks (published figures for the underlying model)

The 8.4 MB model, beam search, on the seven public English test sets of
the Open ASR Leaderboard — average word error rate (WER), lower is better:

| Model | Size | Average WER |
|---|---:|---:|
| **Plutarch's model** | **8.4 MB** | **14.59 %** |
| Whisper-tiny.en | 75 MB | 15.85 % |
| Moonshine-tiny | 54 MB | 15.87 % |
| Cactus Whistle | 16.9 MB | 16.01 % |
| Whisper-base.en | 145 MB | 12.55 % |

On AMI meeting recordings it scores 16.97 % WER against
Whisper-base.en's 17.34 % at one seventeenth of the size. On digital silence
it emits nothing (0 of 100 clips), where the Whisper checkpoints tested
emitted text on every clip. Reported speed: 2,023× real time on an M5
MacBook (one hour of audio in 1.8 seconds).

These are the model publisher's measurements, cited as published, not
Plutarch's independent testing; sources in `ATTRIBUTION.md`. English only.

## Licence

- **Plutarch wrapper code** (this repo): Source-Available Licence 1.0 —
  individual use open; Linux distributions may not package or redistribute
  without prior written permission. See `LICENSE`.
- **Underlying model weights, tokenizer and engine libraries**: community
  licence, full text in `LICENSE-MODEL.md`, attribution in
  `ATTRIBUTION.md`. Free for personal, research and education use, and for
  organisations under US$1M annual revenue **and** under US$1M funding —
  including in products, after registering the commercial use once, free
  (link in the licence file). Larger organisations need a commercial
  licence from the model publisher. Redistribution and hosting are allowed
  under the same terms, with the licence included and recipients bound by
  it. Do not use it to record or transcribe people where the law requires
  their consent and you do not have it.

## Support

amexsimoes@gmail.com — Americo Simoes (OLYSSIPO).
