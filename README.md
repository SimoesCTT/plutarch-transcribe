# Plutarch — speech to text

![Plutarch — golden bust, voice becoming written lines, corn emblem](docs/cover.png)

**Offline English transcription on your own machine. Your audio never leaves your computer.**

Plutarch turns recordings into punctuated, capitalised text locally — meetings,
interviews, lectures, voice notes — with no account and no cloud upload.

**Powered by Phonon, Fermion Research.** Plutarch is built around Fermion
Research's Phonon Nano model: an 8.4 MB English speech-recognition model,
smaller than one minute of CD-quality audio.

Landing page: https://simoesctt.github.io/plutarch-transcribe/

## Pricing — pay to use

| | Free demo | Plutarch Pro — US$9/month |
|---|---|---|
| Files | 1 at a time, 3 a day | Batch: many files or a whole folder |
| Output | Plain text | Plain text + word timestamps |
| Subtitle export | — | SRT, VTT and JSON |
| Daily limit | 3 files | None |

Subscribe (Stripe, Singapore): _checkout link being wired up — email
amexsimoes@gmail.com and you will be sent the link._
Also on Payhip: _listing being wired up._

After payment you are emailed a monthly unlock code:

```bash
plutarch unlock YOUR-CODE
plutarch status
```

A code unlocks Pro until the end of its month; a fresh code is emailed on
each renewal. Support: amexsimoes@gmail.com. No refunds.

## Install

```bash
pip install -U fermion-research   # the Phonon Nano runtime + weights
pip install .                     # Plutarch itself, from this repo
```

The 8.4 MB Phonon Nano weights and tokenizer are fetched on first use and
checksum-verified by the runtime. Input: wav, mp3, m4a, flac and other common
audio formats.

No install handy? Fermion's browser demo runs the same weights on your
device: https://www.fermionresearch.com/research/phonon-nano/

### Platform note (honest)

Fermion's launch material put the open pip kernels on Apple silicon Macs,
with Linux/Windows/Nvidia/phones via the Phonon SDK. Newer
`fermion-research` releases ship Linux and Windows wheels and state the
speech models run on any CPU. Plutarch itself is plain Python and runs
wherever the runtime does; if the runtime cannot run on your machine,
Plutarch says so plainly instead of failing silently.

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

## Benchmarks (Fermion Research's published figures)

Phonon Nano, 8.4 MB, beam search, on the seven public English test sets of
the Open ASR Leaderboard — average word error rate (WER), lower is better:

| Model | Size | Average WER |
|---|---:|---:|
| **Phonon Nano** | **8.4 MB** | **14.59 %** |
| Whisper-tiny.en | 75 MB | 15.85 % |
| Moonshine-tiny | 54 MB | 15.87 % |
| Cactus Whistle | 16.9 MB | 16.01 % |
| Whisper-base.en | 145 MB | 12.55 % |

On AMI meeting recordings Phonon Nano scores 16.97 % WER against
Whisper-base.en's 17.34 % at one seventeenth of the size. On digital silence
it emits nothing (0 of 100 clips), where the Whisper checkpoints tested
emitted text on every clip. Fermion reports 2,023× real time on an M5
MacBook (one hour of audio in 1.8 seconds).

Sources: Fermion Research launch post
https://www.fermionresearch.com/research/phonon-nano/ and model card
https://huggingface.co/FermionResearch/Phonon-Nano — these are Fermion's own
measurements, cited as published, not Plutarch's independent testing.
English only.

## Licence and attribution

- **Plutarch wrapper code** (this repo): Source-Available Licence 1.0 —
  individual use open; Linux distributions may not package or redistribute
  without prior written permission. See `LICENSE`.
- **Phonon Nano weights, tokenizer and engine libraries**: Fermion
  Community License, full text in `LICENSE-PHONON-NANO.md`. Free for
  personal, research and education use, and for organisations under
  US$1M annual revenue **and** under US$1M funding — including in
  products, after registering the commercial use once, free, at
  https://fermionresearch.com/phonon/register. Larger organisations need
  a commercial licence from Fermion Research
  (https://fermionresearch.com/deploy). Redistribution and hosting are
  allowed under the same terms, with the licence included and recipients
  bound by it. Do not use it to record or transcribe people where the law
  requires their consent and you do not have it.
- Attribution, as the licence requires: **Powered by Phonon, Fermion
  Research.** Phonon Nano is Fermion Research's model, trained from
  scratch by them; Plutarch is an independent product built around it and
  is not affiliated with or endorsed by Fermion Research. "Phonon" and
  "Fermion Research" are their trademarks.
- Note: Fermion's launch post says Fermion Community License 1.0; the
  licence file currently shipped with the weights on Hugging Face says
  version 1.1, and that shipped text is what is reproduced here.

## Support

amexsimoes@gmail.com — Americo Simoes (OLYSSIPO).
