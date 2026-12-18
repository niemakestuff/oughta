"""The README's agent session: an agent app in a terminal, with the input box at the bottom."""
import sys
from xml.sax.saxutils import escape

out = sys.argv[1]
FS, LH, CW = 14, 22, 8.43
W, T = 720, 17.0
X0, TOP = 28, 70  # transcript: left edge, first baseline
GREEN, RED, DIM, FG, PROMPT, AGENT = "#3fb950", "#f85149", "#8b949e", "#e6edf3", "#79c0ff", "#d2a8ff"
ROWS = 14
BOX_Y = TOP + ROWS * LH + 8
H = BOX_Y + 40 + 34

anims, body = [], []
k = 0


def vis(*spans):
    """A class visible during each (start, end) span; end None = until the loop fades out."""
    global k
    k += 1
    frames = []
    last = 0.0
    for start, end in spans:
        p0 = start / T * 100
        frames.append(f"{last:.2f}%,{p0:.2f}%{{opacity:0}}")
        if end is None:
            frames.append(f"{p0 + 0.01:.2f}%,93%{{opacity:1}}97%,100%{{opacity:0}}")
            last = None
            break
        p1 = end / T * 100
        frames.append(f"{p0 + 0.01:.2f}%,{p1:.2f}%{{opacity:1}}")
        last = p1 + 0.01
    if last is not None:
        frames.append(f"{last:.2f}%,100%{{opacity:0}}")
    anims.append(f"@keyframes a{k}{{{''.join(frames)}}}.a{k}{{animation:a{k} {T}s linear infinite}}")
    return f"h a{k}"


def at(x, y, s, color, cls, extra=""):
    body.append(f'<text x="{x:.1f}" y="{y}" fill="{color}" class="{cls}"{extra} xml:space="preserve">{escape(s)}</text>')


def row(r, col, s, color, cls, extra=""):
    at(X0 + col * CW, TOP + r * LH, s, color, cls, extra)


REQUEST = "Refunds only within 30 days of delivery."
box_text_y = BOX_Y + 25

# The input box: placeholder, then the request typed into it, then it's sent.
t = 0.6
typing_start = t + 0.4
sent = typing_start + len(REQUEST) * 0.055 + 0.5
at(X0, box_text_y, "›", PROMPT, "")
at(X0 + 2 * CW, box_text_y, "Ask your agent", DIM, vis((0, typing_start), (sent, None)))
for i, ch in enumerate(REQUEST):
    at(X0 + (2 + i) * CW, box_text_y, ch, FG, vis((typing_start + i * 0.055, sent)))

# The request moves up into the transcript.
t = sent
cls = vis((t, None))
body.append(f'<rect x="16" y="{TOP - 16}" width="{W - 32}" height="24" rx="5" fill="#21262d" class="{cls}"/>')
row(0, 0, "›", PROMPT, cls)
row(0, 2, REQUEST, FG, cls)

# The agent works, then answers.
t += 0.4
w0, t = t, t + 1.4
row(2, 0, "✻ Working…", DIM, vis((w0, t)), ' font-style="italic" data-spinner="1"')
cls = vis((t, None))
row(2, 0, "●", AGENT, cls)
row(2, 2, "Added an ought to oughts/app/behavior.yaml:", FG, cls)
t += 0.35
row(3, 2, '"Orders can be refunded within 30 days of delivery, and not after."', FG, vis((t, None)))
t += 0.35
row(4, 2, "Wrote a check for it; its test cases pass.", FG, vis((t, None)))
t += 0.6
for r, cmd, result in [
    (6, "oughta lock refund_window", [(2, "✓ locked: refund_window", GREEN)]),
    (9, "oughta run", [(2, "✗ FAIL", RED), (13, "refund_window  0.8s", FG)]),
]:
    w0, t = t, t + 0.9
    row(r, 0, "✻ Running " + cmd + "…", DIM, vis((w0, t)), ' font-style="italic" data-spinner="1"')
    cls = vis((t, None))
    row(r, 0, "●", AGENT, cls)
    row(r, 2, "Ran", DIM, cls)
    row(r, 6, cmd, FG, cls)
    t += 0.3
    cls = vis((t, None))
    for col, s, color in result:
        row(r + 1, col, s, color, cls)
    t += 0.5
row(11, 4, "a refund 31 days after delivery was accepted", DIM, vis((t - 0.5, None)))
t += 0.5
cls = vis((t, None))
row(13, 0, "●", AGENT, cls)
row(13, 2, "The check found a bug: late refunds are accepted. Fix it?", FG, cls)
t += 0.5
assert t < T * 0.7, t

svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" role="img" aria-labelledby="title">
<title id="title">An AI agent app. You type into its input box: Refunds only within 30 days of delivery. The agent adds an ought to oughts/app/behavior.yaml, "Orders can be refunded within 30 days of delivery, and not after.", writes a check for it whose test cases pass, runs oughta lock refund_window (locked) and oughta run (FAIL refund_window: a refund 31 days after delivery was accepted), and asks whether to fix the bug.</title>
<style>
text{{font-family:ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,"Liberation Mono",monospace;font-size:{FS}px}}
.h{{opacity:0}}
{"".join(anims)}
@media (prefers-reduced-motion:reduce){{.h{{animation:none!important;opacity:1!important}}[data-spinner]{{display:none}}}}
</style>
<rect x="0.5" y="0.5" width="{W - 1}" height="{H - 1}" rx="10" fill="#161b22" stroke="#30363d"/>
<circle cx="22" cy="20" r="6" fill="#ff5f56"/><circle cx="42" cy="20" r="6" fill="#ffbd2e"/><circle cx="62" cy="20" r="6" fill="#27c93f"/>
<text x="{W / 2}" y="25" fill="{DIM}" text-anchor="middle" style="font-size:12px">your agent</text>
<line x1="0" y1="38" x2="{W}" y2="38" stroke="#30363d"/>
<rect x="16.5" y="{BOX_Y + 0.5}" width="{W - 33}" height="39" rx="8" fill="#0d1117" stroke="#484f58"/>
<text x="{X0}" y="{BOX_Y + 62}" fill="{DIM}" style="font-size:12px">my-project</text>
{chr(10).join(body)}
</svg>
'''
open(out, "w", encoding="utf-8", newline="\n").write(svg)
print("ok", t, H)
