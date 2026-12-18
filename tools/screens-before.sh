#!/usr/bin/env bash
# Before the Screens check's first start (screens.yml, after the APK is installed), with adb on hand:
#   - the made-up person has already answered "Allow screenshots in this app?" with Allow (shared_prefs/Prefs.xml,
#     which the Rust app takes over at its first start). Until it's answered the app hides itself from screenshots, so
#     every picture came out black (found by Price Tracker's check, 17 Dec);
#   - made-up accounts, categories, this month's entries and a plan, as 0.2.1 kept them (files/budget/*.json), which
#     the app takes over at its first start, so Home, Activity, Budget and Insights are pictured with something in
#     them (Plenty Core 0.32.0's PLENTY_SCREENS_BEFORE; nothing here is anyone's real money);
#   - then the app's test data, if it has a seed script (PLENTY_PKG set, as plenty-apps' shared check ran it).
# A broken step fails the check.
# Usage: screens-before.sh <package> [seed script]
set -euo pipefail
pkg="${1:-${PLENTY_PKG:?the package of the app}}"
seed="${2:-}"
adb shell am force-stop "$pkg"
tmp="$(mktemp)"
printf '%s\n' "<?xml version='1.0' encoding='utf-8' standalone='yes' ?>" '<map>' \
  '    <boolean name="plenty_screenshots_asked" value="true" />' \
  '    <boolean name="plenty_secure_screen" value="false" />' '</map>' > "$tmp"
# through /data/local/tmp, as the seeds do (adb exec-in doesn't run a quoted shell line)
adb push "$tmp" /data/local/tmp/plenty-prefs.xml >/dev/null
adb shell chmod 644 /data/local/tmp/plenty-prefs.xml
adb shell "run-as $pkg sh -c 'mkdir -p shared_prefs && cp /data/local/tmp/plenty-prefs.xml shared_prefs/Prefs.xml'"
adb shell rm -f /data/local/tmp/plenty-prefs.xml
rm -f "$tmp"
[ "$(adb shell "run-as $pkg cat shared_prefs/Prefs.xml" | grep -c 'plenty_secure_screen" value="false"')" = 1 ] || { echo "screenshots: not allowed"; exit 1; }
echo "screenshots allowed"
d="$(mktemp -d)"
mkdir -p "$d/budget"
python3 - "$d/budget" <<'PY'
import datetime, json, sys
d = sys.argv[1]
today = datetime.date.today()
first = today.replace(day=1)
def meta():
    return {"remote": "", "rev": 0, "dirty": True, "ownerId": "", "share": "private", "viewOnly": False, "phoneOnly": False}
def put(name, rows):
    json.dump(rows, open(f"{d}/{name}", "w"))
accounts = [("a_bills", "Bills", -12624983, False), ("a_spending", "Spending", -16738680, False), ("a_savings", "Savings", -10011977, True)]
put("accounts.json", [{"id": i, "name": n, "colour": c, "icon": "wallet", "startCents": 0, "purpose": "", "saving": s,
    "daily": i == "a_spending", "archived": False, "order": k, "updated": 1797000000000, "meta": meta()}
    for k, (i, n, c, s) in enumerate(accounts)])
cats = [("c_groceries", "Groceries", "spend"), ("c_eating", "Eating out", "spend"), ("c_petrol", "Petrol", "spend"),
        ("c_power", "Power", "spend"), ("c_pay", "Pay", "income")]
put("categories.json", [{"id": i, "name": n, "icon": "tag", "colour": 0, "kind": k, "account": "", "order": o,
    "archived": False, "updated": 1797000000000, "meta": meta()} for o, (i, n, k) in enumerate(cats)])
day = lambda n: max(first, today - datetime.timedelta(days=n)).isoformat()
txns = [("t_1", "income", 231000, "a_spending", "c_pay", 6, "Pay"), ("t_2", "expense", 8640, "a_spending", "c_groceries", 4, "Weekly shop"),
        ("t_3", "expense", 2250, "a_spending", "c_eating", 2, ""), ("t_4", "expense", 6815, "a_spending", "c_petrol", 1, "Fuel"),
        ("t_5", "expense", 14200, "a_bills", "c_power", 3, "Power bill")]
put("transactions.json", [{"id": i, "type": ty, "cents": c, "account": a, "toAccount": "", "category": cat,
    "date": day(n), "note": note, "receipt": "", "group": "", "goal": "", "recurring": "", "updated": 1797000000000,
    "meta": meta()} for i, ty, c, a, cat, n, note in txns])
plans = [("p_1", "a_spending", "c_groceries", 60000), ("p_2", "a_spending", "c_eating", 15000), ("p_3", "a_spending", "c_petrol", 25000),
         ("p_4", "a_bills", "c_power", 30000)]
put("plans.json", [{"id": i, "period": first.isoformat(), "account": a, "category": c, "cents": cents, "updated": 1797000000000,
    "meta": meta()} for i, a, c, cents in plans])
PY
tar -C "$d" -cf "$d.tar" budget
adb push "$d.tar" /data/local/tmp/plenty-seed.tar >/dev/null
adb shell chmod 644 /data/local/tmp/plenty-seed.tar
adb shell "run-as $pkg sh -c 'mkdir -p files && cd files && tar -xf /data/local/tmp/plenty-seed.tar'"
adb shell rm -f /data/local/tmp/plenty-seed.tar
rm -rf "$d" "$d.tar"
[ "$(adb shell "run-as $pkg ls files/budget" | grep -c 'json')" -ge 4 ] || { echo "made-up money: not put in"; exit 1; }
echo "made-up money put in"
if [ -n "$seed" ]; then
  PLENTY_PKG="$pkg" bash "$seed"
fi
