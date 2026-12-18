import sys
from xml.sax.saxutils import escape

out = sys.argv[1]
FS, LH, CW = 14, 22, 8.43
X0, Y0 = 24, 64
GREEN, RED, YELLOW, DIM, FG, PROMPT = "#3fb950", "#f85149", "#d29922", "#8b949e", "#e6edf3", "#7ee787"
T = 14.0  # loop length, seconds

# (kind, payload): "cmd" = typed command; "line" = list of (col, text, color)
script = [
    ("cmd", "oughta run"),
    ("line", [(0, "✓ PASS", GREEN), (11, "login_rate_limited", FG), (31, "1.4s", DIM)]),
    ("line", [(0, "✗ FAIL", RED), (11, "refund_window", FG), (31, "0.8s", DIM)]),
    ("line", [(11, "a refund 31 days after delivery was accepted", FG)]),
    ("line", [(0, "✓ PASS", GREEN), (11, "backups_fresh", FG), (31, "0.2s", DIM)]),
    ("blank", None),
    ("line", [(0, "2 passed, 1 failed · 1.5s total", FG)]),
    ("blank", None),
    ("cmd", "oughta status"),
    ("line", [(0, "✗ FAIL", RED), (11, "app", FG)]),
    ("line", [(0, "✗ FAIL", RED), (13, "behavior", FG)]),
    ("line", [(0, "✓ PASS", GREEN), (15, "login_rate_limited", FG), (35, "0s ago", DIM)]),
    ("line", [(0, "✗ FAIL", RED), (15, "billing", FG)]),
    ("line", [(0, "✗ FAIL", RED), (17, "refund_window", FG), (35, "0s ago", DIM)]),
    ("line", [(0, "- WIP", DIM), (17, "export_csv", DIM)]),
    ("line", [(0, "✓ PASS", GREEN), (11, "infra", FG)]),
    ("line", [(0, "✓ PASS", GREEN), (13, "servers", FG)]),
    ("line", [(0, "✓ PASS", GREEN), (15, "backups_fresh", FG), (35, "0s ago", DIM)]),
]

rows = len(script)
W = 720
H = Y0 + rows * LH + 12
anims, body = [], []
t, k = 0.6, 0

def appear(at):
    global k
    k += 1
    p = at / T * 100
    anims.append(
        f"@keyframes a{k}{{0%,{p:.2f}%{{opacity:0}}{p + 0.01:.2f}%,93%{{opacity:1}}97%,100%{{opacity:0}}}}"
        f".a{k}{{animation:a{k} {T}s linear infinite}}"
    )
    return f"a{k}"

for row, (kind, payload) in enumerate(script):
    y = Y0 + row * LH
    if kind == "cmd":
        body.append(f'<text x="{X0}" y="{y}" fill="{PROMPT}" class="{appear(t)}">$</text>')
        t += 0.25
        for i, ch in enumerate(payload):
            body.append(f'<text x="{X0 + (2 + i) * CW:.1f}" y="{y}" fill="{FG}" class="{appear(t)}">{escape(ch)}</text>')
            t += 0.07
        t += 1.05
    elif kind == "line":
        cls = appear(t)
        for col, text, color in payload:
            body.append(f'<text x="{X0 + col * CW:.1f}" y="{y}" fill="{color}" class="{cls}" xml:space="preserve">{escape(text)}</text>')
        t += 0.16
    else:
        t += 0.1
    if kind == "line" and row == 6:
        t += 1.2
assert t < T * 0.8, t

svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title">
<title id="title">oughta run: two oughts pass, refund_window fails with its reason. oughta status: the failure rolls up through billing and behavior to app; infra passes.</title>
<style>
text{{font-family:ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,"Liberation Mono",monospace;font-size:{FS}px;opacity:0}}
{"".join(anims)}
@media (prefers-reduced-motion:reduce){{text{{animation:none!important;opacity:1!important}}}}
</style>
<rect x="0.5" y="0.5" width="{W - 1}" height="{H - 1}" rx="10" fill="#161b22" stroke="#30363d"/>
<circle cx="22" cy="20" r="6" fill="#ff5f56"/><circle cx="42" cy="20" r="6" fill="#ffbd2e"/><circle cx="62" cy="20" r="6" fill="#27c93f"/>
<text x="{W / 2}" y="25" fill="{DIM}" text-anchor="middle" style="opacity:1;font-size:12px">my-project</text>
{chr(10).join(body)}
</svg>
'''
open(out, "w", encoding="utf-8", newline="\n").write(svg)
print("ok", t, H)
