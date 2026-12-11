#!/usr/bin/env bash
# Fail-capable client-oracle check for smithingtemplateviewer slice 0.1.0.
#
# The launcher-built game carries the flat SDK package. One offscreen creative
# world, then parsed readouts through horizon-ctl:
#   1. /smithingtemplateviewer open loads the vanilla smithing_trim catalogue;
#   2. status parses a real recipe count and selection index;
#   3. ctl ui reads the mod screen's widget labels with the parsed template,
#      base, material, pattern and result ids plus the expanded detail pane
#      (pattern name, decal flag resolved from the pattern's
#       trim_pattern/<path>.json data file — unknown only when that file
#       is unreadable — base -> result preview from the loaded pattern);
#   4. /smithingtemplateviewer next moves the parsed detail label from bolt to
#      coast and the chat status reports pattern=minecraft:coast, then Previous
#      restores it (a differential, so a hardcoded label cannot pass);
#   5. Escape closes the mod screen.
#
# CONTROL=1 runs the same scenario on the unmodded game and must FAIL (no
# command reply, no mod screen). SELFTEST=1 asserts an impossible label on the
# modded game and must FAIL. Both keep a FAIL verdict and a non-zero EXIT.
set -uo pipefail
trap 'echo "FAILED at line $LINENO: $BASH_COMMAND" >&2' ERR

CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
EV=$CLONE/ports/_shared/evidence/smithingtemplateviewer-e2e
CTL=${CTL:-}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/home/adlf/.cache/horizon-e2e/scratch/smithingtemplateviewer-e2e.sock}
SELFTEST=${SELFTEST:-0}
CONTROL=${CONTROL:-0}

[ -n "$CTL" ] && [ -x "$CTL" ] || { echo "missing CTL from launcher-game.sh env" >&2; exit 1; }
PLAY_GAME=$GAME
if [ "$CONTROL" = 1 ]; then
    [ -n "$CONTROL_GAME" ] && [ -x "$CONTROL_GAME" ] || {
        echo "missing CONTROL_GAME" >&2; exit 1;
    }
    PLAY_GAME=$CONTROL_GAME
fi
[ -x "$PLAY_GAME" ] || { echo "missing game $PLAY_GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources $RES" >&2; exit 1; }

SCRATCH=$(mktemp -d "${E2E_TMP:-/home/adlf/.cache/horizon-e2e/scratch}/stv-home.XXXXXX")
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
say() { echo "== $* =="; }
chat() { # /smithingtemplateviewer <args> -> the parsed reply line, or empty
    ctl chat "/smithingtemplateviewer $*" >/dev/null
    ctl wait 2 >/dev/null
    ctl messages 12 | jq -r '.chat[]' | grep -m1 '^smithingtemplateviewer:' || true
}
line() { chat "$@" | sed 's/^smithingtemplateviewer: //'; }
screen_now() { ctl state | jq -r '.screen // ""'; }
has() { case "$1" in *"$2"*) return 0 ;; *) return 1 ;; esac; }
ui_labels() { ctl ui | jq -r '.widgets[] | (.label // ""), (.value // "")'; }

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    cp "$SCRATCH/game/logs/latest.log" "$EV/e2e-0.1.7-game.log" 2>/dev/null || true
    rm -rf "$SCRATCH"
    echo "EXIT:$status"
}
trap cleanup EXIT

say "launch $([ "$CONTROL" = 1 ] && echo unmodded-control || echo modded) --game $PLAY_GAME"
"$CTL" --socket "$SOCK" launch \
    --game "$PLAY_GAME" --world SmithingTemplateViewerE2E --seed 20261125 --creative --offscreen --wait \
    --game-dir "$SCRATCH/game" --resources "$RES" >/dev/null || fail "the game did not launch"
ctl wait-ready 180 >/dev/null || fail "the world never became ready"

if [ "$CONTROL" = 1 ]; then
    say "CONTROL: the unmodded game must not answer /smithingtemplateviewer"
    status=$(line status)
    [ -z "$status" ] || fail "the control game answered /smithingtemplateviewer: $status"
    chat open >/dev/null
    ctl wait 2 >/dev/null
    [ "$(screen_now)" = mod ] && fail "the control game opened a mod screen"
    echo "  without the package: no /smithingtemplateviewer reply and no mod screen"
    fail "control run intentionally ends non-zero (the modded assertions do not hold)"
fi

say "open the viewer and parse the loaded smithing_trim catalogue"
reply=$(chat open); echo "open: $reply"
has "$reply" "recipes=" || fail "open did not report a catalogue: $reply"
status=$(line status); echo "status: $status"
count=$(echo "$status" | sed -n 's/.*recipes=\([0-9][0-9]*\).*/\1/p')
[ "$count" = 18 ] || fail "expected recipes=18 from the loaded game data, got $count: $status"
has "$status" "selected=1/$count" || fail "the first row is not selected: $status"
[ "$(screen_now)" = mod ] || fail "open did not open a mod screen (screen=$(screen_now))"

say "ctl ui reads the parsed widget labels (the client oracle)"
echo "RAW CTL UI: $(ctl ui)"
labels=$(ui_labels)
echo "$labels" | grep -F 'Smithing Trim Viewer' >/dev/null || fail "no viewer title widget: $labels"
detail_before=$(echo "$labels" | grep -m1 '^template=.*_armor_trim_smithing_template' || true)
[ -n "$detail_before" ] || fail "no parsed template label in ctl ui: $labels"
echo "  detail: $detail_before"
has "$detail_before" "minecraft:bolt_armor_trim_smithing_template" || fail "the first detail pane is not bolt: $detail_before"
has "$detail_before" "name=Bolt" || fail "the pattern name is missing from the detail pane: $detail_before"
has "$detail_before" "decal=false" || fail "the bolt registry-reference pattern must resolve decal=false from its trim_pattern/bolt.json data file: $detail_before"
has "$detail_before" "preview=#minecraft:trimmable_armor->#minecraft:trimmable_armor" \
    || fail "the base -> result preview is missing from the detail pane: $detail_before"
echo "$labels" | grep -F 'material=#minecraft:trim_materials' >/dev/null \
    || fail "no trim material tag in the parsed label"
echo "$labels" | grep -F 'pattern=minecraft:' >/dev/null || fail "no trim pattern in the parsed label"
echo "$labels" | grep -F 'result=#minecraft:trimmable_armor' >/dev/null \
    || fail "no result id in the parsed label"
echo "$labels" | grep -qE "^smithingtemplateviewer: recipes=$count selected=1/$count" \
    || fail "the parsed status widget is missing or stale: $labels"
echo "$labels" | grep -qF '< Previous' || fail "the Previous button is absent: $labels"

say "differential: the /smithingtemplateviewer next chat path moves detail bolt -> coast"
ctl chat "/smithingtemplateviewer next" >/dev/null; ctl wait 3 >/dev/null
msgs=$(ctl messages 12 | jq -r '.chat[]')
echo "ctl messages after next: $msgs"
echo "$msgs" | grep -F "smithingtemplateviewer: recipes=$count selected=2/$count" \
    | grep -F 'pattern=minecraft:coast' >/dev/null \
    || fail "chat status does not report selected=2/$count and pattern=minecraft:coast: $msgs"
detail_after=$(ui_labels | grep -m1 '^template=' || true)
has "$detail_after" "minecraft:coast_armor_trim_smithing_template" \
    || fail "the parsed detail label did not move to coast: $detail_after"
[ "$detail_after" != "$detail_before" ] || fail "Next did not change the parsed detail label: $detail_after"
echo "  now: $detail_after"
has "$detail_after" "name=Coast" || fail "the coast pattern name is missing: $detail_after"
has "$detail_after" "decal=false" || fail "the coast registry-reference pattern must resolve decal=false from its trim_pattern/coast.json data file: $detail_after"

say "Previous restores the parsed detail label"
prev_id=$(ctl ui | jq -r '.widgets[] | select(.label == "< Previous") | .id' | head -1)
[ -n "$prev_id" ] || fail "the Previous button id is absent from ctl ui"
ctl click "$prev_id" >/dev/null; ctl wait 3 >/dev/null
detail_back=$(ui_labels | grep -m1 '^template=' || true)
[ "$detail_back" = "$detail_before" ] || fail "Previous did not restore the parsed detail label: $detail_back"

# --- slices 0.1.5/0.1.6: item-preview icon strip at select 1 (bolt) --------
# Strip derivation (stated before playing): panel GUI x=23..403, y=8..232;
# inner area bottom = 222. The pure layout rule (runtime::icon_layout)
# bottom-anchors the strip at GUI y=222-16=206, x=inner_x=33, cells 16 px at
# a 20 px pitch (template/base/material/result). bolt is select 1; cell 0
# ([33,206,16,16]) carries the bolt template icon itself. The base/result
# slot is the tag #minecraft:trimmable_armor and the material slot is
# #minecraft:trim_materials; each cell 1-3 draws the slot's representative
# member (first sorted concrete member of the loaded ingredient):
# cell 1 base = minecraft:chainmail_boots, cell 2 material =
# minecraft:amethyst_shard, cell 3 result = minecraft:chainmail_boots.
# A strip pixel is any decoded pixel != the opaque panel fill (18,20,24).
say "select-1 screenshot: bolt template + tag-representative icons in the strip"
SHOT1=$EV/e2e-0.1.7-select1.png
mkdir -p "$(dirname "$SHOT1")"
ctl wait 240 >/dev/null
ctl screenshot "$SHOT1" >/dev/null || fail "ctl screenshot did not write the select-1 frame"
[ -s "$SHOT1" ] || fail "the select-1 screenshot file is empty"
echo "  screenshot(select 1): $SHOT1 ($(stat -c%s "$SHOT1") bytes)"
strip_counts=$(python3 - "$SHOT1" <<'PYEOF'
import struct, sys, zlib
data = open(sys.argv[1], "rb").read()
assert data[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
pos = 8
idat = b""
w = h = depth = ctype = None
while pos < len(data):
    ln, kind = struct.unpack(">I4s", data[pos:pos+8])
    chunk = data[pos+8:pos+8+ln]
    if kind == b"IHDR":
        w, h, depth, ctype = struct.unpack(">IIBB", chunk[:10])
    elif kind == b"IDAT":
        idat += chunk
    elif kind == b"IEND":
        break
    pos += 12 + ln
assert depth == 8 and ctype in (2, 6), f"unsupported PNG depth={depth} type={ctype}"
bpp = 4 if ctype == 6 else 3
raw = zlib.decompress(idat)
stride = w * bpp
rows = []
prev = bytearray(stride)
off = 0
for _y in range(h):
    f = raw[off]; off += 1
    line = bytearray(raw[off:off+stride]); off += stride
    if f == 1:
        for i in range(bpp, stride): line[i] = (line[i] + line[i-bpp]) & 0xFF
    elif f == 2:
        for i in range(stride): line[i] = (line[i] + prev[i]) & 0xFF
    elif f == 3:
        for i in range(stride):
            a = line[i-bpp] if i >= bpp else 0
            line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
    elif f == 4:
        for i in range(stride):
            a = line[i-bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i-bpp] if i >= bpp else 0
            p = a + b - c
            pa, pb, pc = abs(p-a), abs(p-b), abs(p-c)
            pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
            line[i] = (line[i] + pr) & 0xFF
    rows.append(bytes(line))
    prev = line
def px(x, y):
    o = x * bpp
    return rows[y][o], rows[y][o+1], rows[y][o+2]
sx, sy = w / 427.0, h / 240.0
def cell_count(gx, gy, gs):
    x0, x1 = int(gx * sx), int((gx + gs) * sx)
    y0, y1 = int(gy * sy), int((gy + gs) * sy)
    return sum(1 for y in range(y0, y1) for x in range(x0, x1) if px(x, y) != (18, 20, 24))
cells = [cell_count(33 + i * 20, 206, 16) for i in range(4)]
template = cells[0]
others = sum(cells[1:])
print(f"png={w}x{h} CELL0={cells[0]} CELL1={cells[1]} CELL2={cells[2]} CELL3={cells[3]} STRIP_TEMPLATE={template} STRIP_OTHER_CELLS={others}")
PYEOF
) || fail "the PNG strip parse failed: $strip_counts"
echo "  strip: $strip_counts"
template_count=$(echo "$strip_counts" | sed -n 's/.*STRIP_TEMPLATE=\([0-9]*\).*/\1/p')
other_count=$(echo "$strip_counts" | sed -n 's/.*STRIP_OTHER_CELLS=\([0-9]*\).*/\1/p')
cell1_count=$(echo "$strip_counts" | sed -n 's/.*CELL1=\([0-9]*\).*/\1/p')
cell2_count=$(echo "$strip_counts" | sed -n 's/.*CELL2=\([0-9]*\).*/\1/p')
cell3_count=$(echo "$strip_counts" | sed -n 's/.*CELL3=\([0-9]*\).*/\1/p')
[ -n "$template_count" ] && [ -n "$other_count" ] && [ -n "$cell1_count" ] && [ -n "$cell2_count" ] && [ -n "$cell3_count" ] \
    || fail "strip counts missing: $strip_counts"
[ "$template_count" -ge 20 ] || fail "bolt template icon pixels missing from the strip cell (STRIP_TEMPLATE=$template_count)"
[ "$other_count" -gt 0 ] || fail "tag representative cells are empty in the icon strip (STRIP_OTHER_CELLS=$other_count)"
[ "$cell1_count" -ge 20 ] || fail "base representative icon (minecraft:chainmail_boots) missing from strip cell 1 (CELL1=$cell1_count)"
[ "$cell2_count" -ge 20 ] || fail "material representative icon (minecraft:amethyst_shard) missing from strip cell 2 (CELL2=$cell2_count)"
[ "$cell3_count" -ge 20 ] || fail "result representative icon (minecraft:chainmail_boots) missing from strip cell 3 (CELL3=$cell3_count)"
echo "  strip cells occupied: STRIP_TEMPLATE=$template_count CELL1=$cell1_count CELL2=$cell2_count CELL3=$cell3_count STRIP_OTHER_CELLS=$other_count"

# --- slice 0.1.2: the full 18-row list pane and the row selector -------------
say "list prints the full numbered pane and select 18 reaches the wild row"
list_reply=$(chat list); echo "list: ${list_reply:0:160}..."
rows=$(line list | grep -o '[0-9][0-9]*/18 template=' | wc -l)
[ "$rows" -eq 18 ] || fail "the list pane does not number 18 rows (saw $rows)"
has "$list_reply" "1/18 template=minecraft:bolt_armor_trim_smithing_template" \
    || fail "row 1 is not bolt: ${list_reply:0:200}"
has "$list_reply" "18/18 template=minecraft:wild_armor_trim_smithing_template" \
    || fail "row 18 is not wild: ${list_reply:0:200}"

sel_reply=$(chat select 18); echo "select 18: $sel_reply"
has "$sel_reply" "selected=18/18" || fail "select 18 did not select the last row: $sel_reply"
has "$sel_reply" "pattern=minecraft:wild" || fail "select 18 is not the wild pattern: $sel_reply"
row18=$(ui_labels | grep -m1 '^template=.*_armor_trim_smithing_template' || true)
has "$row18" "minecraft:wild_armor_trim_smithing_template" \
    || fail "the parsed detail label did not move to row 18: $row18"
has "$row18" "name=Wild" || fail "the wild pattern name is missing: $row18"
has "$row18" "decal=false" || fail "the wild registry-reference pattern must resolve decal=false from its trim_pattern/wild.json data file: $row18"
echo "  row18: $row18"

say "ctl screenshot of the mod-owned viewer (layout slice 0.1.4, icons 0.1.5-0.1.6)"
SHOT=${SHOT:-$EV/e2e-0.1.7-viewer.png}
mkdir -p "$(dirname "$SHOT")"
# Hide the HUD (chat history and the tutorial overlay) so the band assertion
# below measures the panel's own drawing, not HUD text outside the panel.
# F1 did not hide the chat while the mod screen is open (measured 0.1.4
# first leg), so also let the chat fade out: vanilla chat fades after 10 s
# (200 ticks); wait 240 ticks with no new commands in between.
ctl key f1 tap >/dev/null 2>&1 || ctl key key.keyboard.f1 tap >/dev/null 2>&1 || true
ctl wait 240 >/dev/null
ctl screenshot "$SHOT" >/dev/null || fail "ctl screenshot did not write a frame"
[ -s "$SHOT" ] || fail "the screenshot file is empty"
echo "  screenshot: $SHOT ($(stat -c%s "$SHOT") bytes)"

say "parsed PNG band assertion: no text-coloured pixel in the 2 px bands beside the panel"
# Panel geometry (GUI px, 427x240 offscreen): x=23..403 (380 wide, centred),
# y=8..232. Bands: right = [403,405) GUI x, left = [21,23) GUI x, both over
# y=33..232 GUI (below the title/tactical overlay zone). A text pixel is
# near-white/muted (min channel >=165, spread <=32) or the active-row green.
# Decoded with the stdlib only (zlib PNG unfilter), no PIL on the runner.
band_counts=$(python3 - "$SHOT" <<'PYEOF'
import struct, sys, zlib
data = open(sys.argv[1], "rb").read()
assert data[:8] == b"\x89PNG\r\n\x1a\n", "not a PNG"
pos = 8
idat = b""
w = h = depth = ctype = None
while pos < len(data):
    ln, kind = struct.unpack(">I4s", data[pos:pos+8])
    chunk = data[pos+8:pos+8+ln]
    if kind == b"IHDR":
        w, h, depth, ctype = struct.unpack(">IIBB", chunk[:10])
    elif kind == b"IDAT":
        idat += chunk
    elif kind == b"IEND":
        break
    pos += 12 + ln
assert depth == 8 and ctype in (2, 6), f"unsupported PNG depth={depth} type={ctype}"
bpp = 4 if ctype == 6 else 3
raw = zlib.decompress(idat)
stride = w * bpp
rows = []
prev = bytearray(stride)
off = 0
for _y in range(h):
    f = raw[off]; off += 1
    line = bytearray(raw[off:off+stride]); off += stride
    if f == 1:
        for i in range(bpp, stride): line[i] = (line[i] + line[i-bpp]) & 0xFF
    elif f == 2:
        for i in range(stride): line[i] = (line[i] + prev[i]) & 0xFF
    elif f == 3:
        for i in range(stride):
            a = line[i-bpp] if i >= bpp else 0
            line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
    elif f == 4:
        for i in range(stride):
            a = line[i-bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i-bpp] if i >= bpp else 0
            p = a + b - c
            pa, pb, pc = abs(p-a), abs(p-b), abs(p-c)
            pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
            line[i] = (line[i] + pr) & 0xFF
    rows.append(bytes(line))
    prev = line
def text_pixel(x, y):
    o = x * bpp
    r, g, b = rows[y][o], rows[y][o+1], rows[y][o+2]
    return (min(r, g, b) >= 165 and max(r, g, b) - min(r, g, b) <= 32) or \
           (g >= 200 and g - r >= 50 and g - b >= 50)
sx, sy = w / 427.0, h / 240.0
left_edge = int(23 * sx)
right_edge = int(403 * sx)
y0, y1 = int(33 * sy), int(232 * sy)
left = sum(1 for y in range(y0, y1) for x in range(left_edge-2, left_edge) if text_pixel(x, y))
right = sum(1 for y in range(y0, y1) for x in range(right_edge, right_edge+2) if text_pixel(x, y))
print(f"png={w}x{h} panel_png_x=[{left_edge},{right_edge}) y=[{y0},{y1}) RIGHT_TEXT={right} LEFT_TEXT={left}")
PYEOF
) || fail "the PNG band parse failed: $band_counts"
echo "  band: $band_counts"
right_text=$(echo "$band_counts" | sed -n 's/.*RIGHT_TEXT=\([0-9]*\).*/\1/p')
left_text=$(echo "$band_counts" | sed -n 's/.*LEFT_TEXT=\([0-9]*\).*/\1/p')
[ -n "$right_text" ] && [ -n "$left_text" ] || fail "band counts missing: $band_counts"

if [ "$SELFTEST" = 1 ]; then
    say "SELFTEST: assert the bolt detail still reports decal=unknown — this must fail"
    has "$detail_before" "decal=unknown" \
        || fail "SELFTEST: the bolt detail no longer reports decal=unknown, so the decal assertion can fail (detail: $detail_before)"
    say "SELFTEST: assert strip cells 1-3 ARE empty — this must fail"
    [ "$other_count" -eq 0 ] \
        || fail "SELFTEST: strip cells 1-3 are occupied, so the tag-icon assertion can fail (STRIP_OTHER_CELLS=$other_count CELL1=$cell1_count CELL2=$cell2_count CELL3=$cell3_count)"
    say "SELFTEST: assert the bolt icon strip IS empty — this must fail"
    [ "$template_count" -eq 0 ] \
        || fail "SELFTEST: the bolt icon strip is occupied, so the strip assertion can fail (STRIP_TEMPLATE=$template_count)"
    say "SELFTEST: assert the band right of the panel IS occupied — this must fail"
    [ "$right_text" -gt 0 ] \
        || fail "SELFTEST: the right-edge band is empty, so the band assertion can fail (occupied was 0.1.3 behaviour)"
    say "SELFTEST: assert the OLD (bolt) label after next — this must fail"
    has "$detail_after" "minecraft:bolt_armor_trim_smithing_template" \
        || fail "SELFTEST: the inverted assertion is alive; the old label is gone"
    say "SELFTEST: assert a 19th row exists — this must fail"
    has "$list_reply" "19/18 template=" \
        || fail "SELFTEST: row 19 does not exist, so the list assertion can fail"
fi

say "band assertion: no text pixels beside the panel (both edges asserted)"
[ "$right_text" = 0 ] || fail "text pixels bleed right of the panel edge (RIGHT_TEXT=$right_text)"
[ "$left_text" = 0 ] || fail "text pixels bleed left of the panel edge (LEFT_TEXT=$left_text)"
echo "  bands clean: RIGHT_TEXT=$right_text LEFT_TEXT=$left_text (full label still in ctl ui, see row18 above)"

say "Escape closes the mod screen"
ctl key esc tap >/dev/null; ctl wait 2 >/dev/null
[ "$(screen_now)" = playing ] || fail "Escape did not close the mod screen (screen=$(screen_now))"

echo "PASS: the smithingtemplateviewer package loads the vanilla smithing_trim catalogue at runtime into a mod-owned screen, parses every template/base/material/pattern/result id and the expanded detail pane (pattern name, decal flag resolved from the trim_pattern data files — bolt/coast/wild decal=false — base -> result preview) through ctl ui, moves the parsed label from bolt to coast with /smithingtemplateviewer next and a parsed chat status, restores it on Previous, draws the bolt template icon plus the base/material/result tag representatives (chainmail_boots/amethyst_shard/chainmail_boots) in the inside-panel strip at select 1 with both outside bands still 0, and closes on Escape"
