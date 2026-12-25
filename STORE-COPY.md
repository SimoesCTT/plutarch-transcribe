# Plutarch — store copy and checkout spec

## Stripe (Singapore account) — browser task for parent agent
- Product: Plutarch Pro
- Price: US$9.00 / month, recurring subscription, billed monthly
- Description: Plutarch Pro — batch offline speech-to-text, word timestamps,
  SRT/VTT/JSON subtitle export, no daily limit. Powered by Phonon, Fermion
  Research. Monthly unlock code emailed after payment. Support
  amexsimoes@gmail.com. No refunds.
- After creation: put the buy.stripe.com URL into
  `plutarch_transcribe/pro.py` (STRIPE_PRO_URL), README.md and
  docs/index.html, push, verify checkout page shows US$9/month. No payment.

## Payhip (payhip.com/SimoesCTT) — browser task for parent agent
- Title: Plutarch — Speech to Text (Pro)
- Price: US$9.99 one month? NO — keep US$9/month subscription if Payhip
  memberships allow; otherwise US$9 digital product for one month of Pro,
  stated plainly. Do not invent a different price without Americo.
- Cover: docs/payhip-cover.png (1600×1600). Gallery: docs/cover.png,
  docs/logo.png.
- File delivered: plutarch-transcribe zip (repo archive) — or link-only
  product pointing to GitHub if Payhip allows. Unlock code emailed after
  payment (codes are private, never in the delivered file).
- No refund policy wording. Support amexsimoes@gmail.com.
- After creation: put payhip.com/b/... into pro.py (PAYHIP_URL), README,
  docs/index.html, push, verify live page.

## Fermion registration — browser task for parent agent
Register commercial use (free, required by licence before commercial use
begins) at https://www.fermionresearch.com/phonon/register
- Name: Americo Simoes
- Work email: amexsimoes@gmail.com
- Company: OLYSSIPO
- What are you building: Plutarch — offline English speech-to-text product
  (free demo + Pro US$9/month), powered by Phonon Nano, attribution shown.
- Phonon SDK checkbox: tick it (Linux/Windows/Android kernels wanted).
- Verify confirmation shown; report exact wording. No spend.

## Listing copy (Payhip / stores)
Plutarch — speech to text, offline on your own machine. Your audio never
leaves your computer.

Meetings, interviews, lectures and voice notes become punctuated,
capitalised transcripts locally. Free demo: one file at a time, 3 a day,
plain text. Plutarch Pro (US$9/month): batch transcription of many files
or a whole folder, word timestamps, SRT/VTT/JSON subtitle export, no
daily limit. Monthly unlock code emailed after payment.

Powered by Phonon, Fermion Research — built around the 8.4 MB Phonon Nano
model: 14.59 % average word error rate on the seven public Open ASR
Leaderboard English sets (Fermion's published figures), beating
Whisper-tiny.en (15.85 %, 75 MB) at one ninth of the size. English only.

Install: pip install -U fermion-research, then Plutarch from GitHub.
Support amexsimoes@gmail.com. No refunds.
