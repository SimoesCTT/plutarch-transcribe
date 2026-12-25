"""Plutarch Pro unlock codes.

Monthly codes, fully offline. Only SHA-256 hashes of the codes ship in
this package; there is no master secret in the repository. A code
unlocks Pro until the end of its month. Honest limit: a monthly code
can be shared within its month.

Fulfilment: after payment, the buyer is emailed the current and next
month codes for the first payment, then that month's code on renewal.
Support: amexsimoes@gmail.com
"""

import hashlib
import json
import os
from datetime import date
from pathlib import Path

# month -> sha256(code)
CODE_HASHES = {
    "2026-12": "7d52ae588fd8416545bd19ceaab8cc3748984fba239fc6637c67dea7f01a0a7f",
    "2027-01": "18f32d352cc01006827167f7f51225b63d46ee5be2be66d69b8d22bf7bcc771a",
    "2027-02": "7049790b8ccdbbbcc325256b3a0637e9da2e906bc3b3fd5f522e1d5c33d26a84",
    "2027-03": "62c10176dcf368d7dee6eb6ede18349d7ab806cefa63acf362dd5983bb18412b",
    "2027-04": "c503575b342b57b435e5b580d4cf93499e7fe8e3122f70a8831cfe302efe5e50",
    "2027-05": "f17be435f7f7bd8ee3697b07f2ac7bed0c75b3802449645c435d587a4d8a1fbd",
    "2027-06": "a523acf4e7db921d54012933d24bf37a07dc48817cab3fa41d816f1d7655f2e3",
    "2027-07": "6c587d228fdb233fb8dfc2c2e4c4fe122970bf7e598a9f813202d59f2d2541ff",
    "2027-08": "f80c4ea5d6e85d59bac6cb2be54eacced5a1cf087a616cff272e3c9daaacaac5",
    "2027-09": "a2e837d2028b9b3fcc67141bd935ae491f2d022b3750693b549962ec71c2c7c4",
    "2027-10": "a5c49dd52688e7c9e630b7732be41011f4318cfd3761edf36605ed973a8681f6",
    "2027-11": "38e66504a6d968cc35fd1c9d19b64b41424ab5a6faa402544f2f906b95200ba1",
    "2027-12": "8f2d4568c50b227e2ca024b58e621a92f985b6f6ad162c4724d9d990fb838e77",
    "2028-01": "7dcbe9febab704aa871a9804fa8e4839704308ada747e2d64a5a9bd3978a1c83",
    "2028-02": "0b8dc4a8cc8200d88ada50bef662f6f9865a8ba00768265a6a56a0a0b3caa377",
    "2028-03": "54be4fb128a8cebeab24374b86be025c41c9110b8da70ac31cb6be63b6c4342a",
    "2028-04": "5a1b1bc2371f6c7c60c1782bd59936230960d482b22563cebf7345603f76dcc3",
    "2028-05": "e9ddff2cf4b67e539d32d8c44d0b872a157270504adbf657a2ef2107b087ed31",
    "2028-06": "1dde997e83c31e88a135bd0211933d565622263438dcb33b09bc2941a06a983e",
    "2028-07": "5414681d5666579e5765ef93ccc94d16562b2e892025f2b005c0d9ccc60ccdf0",
    "2028-08": "4fbed5fe8fb18104b0f7353eae1351cb288ffb27cc15e8e78f5d4df6c324f6fa",
    "2028-09": "40114d2637bd6cd1cc17438f4540534bda201bfb3e09156a06eb718c72a1455b",
    "2028-10": "4d4253c5eacdcd91df6260be73747e17e1080df530efd0e2d34f93488d66eb2a",
    "2028-11": "574a7a61705db7cbe59b468237ce2aa1d5e3f633a00ce4794b6bd9df872c387e",
    "2028-12": "d910b3fce8114a1d9432baf08be718ce31b179e42c60ee183134e5fe63198c61"
}

PRO_PRICE = "US$9/month"
# Filled in once the Singapore Stripe link and Payhip listing are live.
STRIPE_PRO_URL = ""  # TODO: buy.stripe.com link for Plutarch Pro US$9/mo
PAYHIP_URL = ""  # TODO: payhip.com/b/... listing


def _state_dir() -> Path:
    override = os.environ.get("PLUTARCH_HOME")
    base = Path(override) if override else Path.home() / ".plutarch"
    base.mkdir(parents=True, exist_ok=True)
    return base


def code_month(code: str):
    """Return the month a code belongs to, or None if it is not a code."""
    digest = hashlib.sha256(code.strip().upper().encode()).hexdigest()
    for month, known in CODE_HASHES.items():
        if digest == known:
            return month
    return None


def unlock(code: str, today=None) -> str:
    """Store a Pro code. Returns the month it unlocks through.

    Raises ValueError for an unknown or expired code.
    """
    today = today or date.today()
    month = code_month(code)
    if month is None:
        raise ValueError("That code is not recognised.")
    if month < today.strftime("%Y-%m"):
        raise ValueError(f"That code expired at the end of {month}.")
    (_state_dir() / "pro.json").write_text(
        json.dumps({"month": month, "code_sha256": hashlib.sha256(code.strip().upper().encode()).hexdigest()})
    )
    return month


def pro_month(today=None):
    """Month Pro is unlocked through, or None if locked/expired."""
    today = today or date.today()
    env_code = os.environ.get("PLUTARCH_PRO_CODE", "")
    if env_code:
        month = code_month(env_code)
        if month and month >= today.strftime("%Y-%m"):
            return month
    state = _state_dir() / "pro.json"
    if state.exists():
        try:
            month = json.loads(state.read_text()).get("month", "")
        except (ValueError, OSError):
            return None
        if month >= today.strftime("%Y-%m"):
            return month
    return None


def is_pro(today=None) -> bool:
    return pro_month(today) is not None


def upsell(feature: str) -> str:
    lines = [
        f"{feature} is a Plutarch Pro feature ({PRO_PRICE}).",
        "Pro unlocks: batch transcription, word timestamps, and SRT/VTT/JSON export, with no daily limit.",
    ]
    if STRIPE_PRO_URL:
        lines.append(f"Subscribe: {STRIPE_PRO_URL}")
    if PAYHIP_URL:
        lines.append(f"Or buy on Payhip: {PAYHIP_URL}")
    if not STRIPE_PRO_URL and not PAYHIP_URL:
        lines.append("To subscribe, email amexsimoes@gmail.com and you will be sent the checkout link and your unlock code.")
    lines.append("After payment you are emailed a monthly unlock code:  plutarch unlock CODE")
    return "\n".join(lines)
