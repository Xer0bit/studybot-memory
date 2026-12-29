#!/usr/bin/env python3
"""Open-then-mark cycle for Ultra items stuck at 'Not started'.

Uses mark_run3.py's proven technique: the row is div[class*="contentItemComponent"],
and the real link to click is the first button/a[id] inside it.
"""
import json
import time

REMOTE = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD, STATE, RES = f"{REMOTE}/cmd.json", f"{REMOTE}/state.json", f"{REMOTE}/js-result.json"


def send(c, w=6):
    json.dump(c, open(CMD, "w"))
    time.sleep(w)


def js(script, w=7):
    open(RES, "w").close()
    json.dump({"op": "js", "script": script}, open(CMD, "w"))
    time.sleep(w)
    try:
        v = json.loads(open(RES).read())
        return json.loads(v) if isinstance(v, str) and v.startswith('"') else v
    except Exception:
        return None


def prepare():
    send({"op": "goto",
          "url": "https://bb.uhasselt.be/ultra/courses/_21005_1/outline"}, 18)
    js('''const rows=[...document.querySelectorAll("button,a")]'''
       '''.filter(e=>/^Online module/i.test((e.innerText||"").trim()));'''
       '''if(rows.length) rows[0].click(); return rows.length;''', 9)
    for _ in range(4):
        n = js('''let n=0;document.querySelectorAll('''
               ''''button[aria-controls^="folder-contents-"][aria-expanded="false"]')'''
               '''.forEach(b=>{b.click();n++;}); return n;''', 5)
        if not n:
            break


def statuses():
    raw = js('''const b=[...document.querySelectorAll("button")].filter(e=>'''
             '''/^Status for /.test(e.getAttribute("aria-label")||""));'''
             '''return b.map(e=>e.getAttribute("aria-label").replace("Status for ","")).join("~~");''', 7)
    out = {}
    for x in (raw or "").split("~~"):
        if ": " in x:
            t, s = x.rsplit(": ", 1)
            out[t] = s
    return out


def open_item(title):
    return js(f'''const t={json.dumps(title)};'''
              '''const bs=[...document.querySelectorAll("button")]'''
              '''.filter(e=>/^Status for /.test(e.getAttribute("aria-label")||""));'''
              '''const b=bs.find(e=>e.getAttribute("aria-label")==="Status for "+t+": Not started");'''
              '''if(!b) return "nobtn";'''
              '''const row=b.closest('div[class*="contentItemComponent"]'); if(!row) return "norow";'''
              '''const l=row.querySelector("button[id], a[id], a[href]")||row.querySelector("a,button");'''
              '''if(!l) return "nolink"; l.click(); return "opened";''', 20)


def mark(title):
    return js(f'''const t={json.dumps(title)};'''
              '''const b=[...document.querySelectorAll("button")]'''
              '''.find(e=>(e.getAttribute("aria-label")||"").startsWith("Status for "+t+":"));'''
              '''if(!b) return "nobtn"; b.click(); return "clicked";''', 6)


TARGETS = ["Introduction", "Influencing attitudes", "Influencing subjective norm",
           "Influencing perceived behavioural control", "1.5 Conclusion", "Conclusion",
           "Submodule 1 - Recap test"]

if __name__ == "__main__":
    prepare()
    for t in TARGETS:
        st = statuses()
        if st.get(t) == "Completed":
            print(f"{t}: already complete")
            continue
        if "not available" in (st.get(t) or ""):
            print(f"{t}: unavailable, skip")
            continue
        r = open_item(t)
        print(f"{t}: open={r} (was {st.get(t)})")
        time.sleep(20)
        prepare()
        r = mark(t)
        time.sleep(4)
        after = statuses().get(t, "absent")
        print(f"   mark={r} -> {after}")
    print("=== done")
