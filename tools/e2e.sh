#!/usr/bin/env bash
# Fail-capable client-oracle check for smithingtemplateviewer slice 0.1.0.
#
# The launcher-built game carries the flat SDK package. One offscreen creative
# world, then parsed readouts through horizon-ctl:
#   1. /smithingtemplateviewer open loads the vanilla smithing_trim catalogue;
#   2. status parses a real recipe count and selection index;
#   3. ctl ui reads the mod screen's widget labels with the parsed template,
#      base, material, pattern and result ids plus the expanded detail pane
#      (pattern name, decal flag or unknown for a registry reference,
#       base -> result preview from the loaded pattern);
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
    cp "$SCRATCH/game/logs/latest.log" "$EV/e2e-0.1.3-game.log" 2>/dev/null || true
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
has "$detail_before" "decal=unknown" || fail "a registry-reference pattern must report decal=unknown (no registry value read at this pin): $detail_before"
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
has "$detail_after" "decal=unknown" || fail "the coast registry-reference pattern must report decal=unknown: $detail_after"

say "Previous restores the parsed detail label"
prev_id=$(ctl ui | jq -r '.widgets[] | select(.label == "< Previous") | .id' | head -1)
[ -n "$prev_id" ] || fail "the Previous button id is absent from ctl ui"
ctl click "$prev_id" >/dev/null; ctl wait 3 >/dev/null
detail_back=$(ui_labels | grep -m1 '^template=' || true)
[ "$detail_back" = "$detail_before" ] || fail "Previous did not restore the parsed detail label: $detail_back"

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
echo "  row18: $row18"

say "ctl screenshot of the mod-owned viewer"
SHOT=${SHOT:-$EV/e2e-0.1.3-viewer.png}
mkdir -p "$(dirname "$SHOT")"
ctl screenshot "$SHOT" >/dev/null || fail "ctl screenshot did not write a frame"
[ -s "$SHOT" ] || fail "the screenshot file is empty"
echo "  screenshot: $SHOT ($(stat -c%s "$SHOT") bytes)"

if [ "$SELFTEST" = 1 ]; then
    say "SELFTEST: assert the OLD (bolt) label after next — this must fail"
    has "$detail_after" "minecraft:bolt_armor_trim_smithing_template" \
        || fail "SELFTEST: the inverted assertion is alive; the old label is gone"
    say "SELFTEST: assert a 19th row exists — this must fail"
    has "$list_reply" "19/18 template=" \
        || fail "SELFTEST: row 19 does not exist, so the list assertion can fail"
fi

say "Escape closes the mod screen"
ctl key esc tap >/dev/null; ctl wait 2 >/dev/null
[ "$(screen_now)" = playing ] || fail "Escape did not close the mod screen (screen=$(screen_now))"

echo "PASS: the smithingtemplateviewer package loads the vanilla smithing_trim catalogue at runtime into a mod-owned screen, parses every template/base/material/pattern/result id and the expanded detail pane (pattern name, decal flag or unknown, base -> result preview) through ctl ui, moves the parsed label from bolt to coast with /smithingtemplateviewer next and a parsed chat status, restores it on Previous, and closes on Escape"
