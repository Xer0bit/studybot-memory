#!/usr/bin/env python3
"""Mark the three BI 'Example:' documents so their parent folders roll up.

Titles repeat (folder and child share a name), so the LAST status button with a
given label is the child, which is the one that must be opened and marked.
Leaves everything under the graded Assignment folder alone.
"""
import json
import time

R = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD, STATE, RES = f"{R}/cmd.json", f"{R}/state.json", f"{R}/js-result.json"
URL = "https://bb.uhasselt.be/ultra/courses/_21005_1/outline"

TARGETS = ["Example: PPT & recording", "Example: portfolio", "Example: accompanying note"]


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
    send({"op": "goto", "url": URL}, 18)
    for lab in ["Course content", "Assignment"]:
        js(f'''const rows=[...document.querySelectorAll("button,a")]'''
           f'''.filter(e=>new RegExp("^{lab}$","i").test((e.innerText||"").trim()));'''
           f'''if(rows.length) rows[0].click(); return rows.length;''', 8)
    for _ in range(5):
        if not js('''let n=0;document.querySelectorAll('''
                  '''"button[aria-controls^=\\"folder-contents-\\"][aria-expanded=\\"false\\"]"'''
                  ''').forEach(b=>{b.click();n++;}); return n;''', 5):
            break


def statuses():
    raw = js('''const b=[...document.querySelectorAll("button")].filter(e=>'''
             '''/^Status for /.test(e.getAttribute("aria-label")||""));'''
             '''return b.map(e=>e.getAttribute("aria-label").replace("Status for ","")).join("~~");''', 7)
    out = {}
    for x in (raw or "").split("~~"):
        if ": " in x:
            t, s = x.rsplit(": ", 1)
            out.setdefault(t, []).append(s)
    return out


def open_last(title):
    return js(f'''const t={json.dumps(title)};'''
              '''const bs=[...document.querySelectorAll("button")]'''
              '''.filter(e=>(e.getAttribute("aria-label")||"").startsWith("Status for "+t+":"));'''
              '''if(!bs.length) return "nobtn"; const b=bs[bs.length-1];'''
              '''const row=b.closest('div[class*="contentItemComponent"]'); if(!row) return "norow";'''
              '''const l=row.querySelector("button[id], a[id], a[href]")||row.querySelector("a,button");'''
              '''if(!l) return "nolink"; l.click(); return "opened";''', 20)


def mark_last(title):
    return js(f'''const t={json.dumps(title)};'''
              '''const bs=[...document.querySelectorAll("button")]'''
              '''.filter(e=>(e.getAttribute("aria-label")||"").startsWith("Status for "+t+":"));'''
              '''if(!bs.length) return "nobtn"; bs[bs.length-1].click(); return "clicked";''', 6)


if __name__ == "__main__":
    for t in TARGETS:
        prepare()
        st = statuses().get(t, ["absent"])
        print(f"{t}: {st}")
        if all(s == "Completed" for s in st):
            print("   already complete")
            continue
        print("   open:", open_last(t))
        time.sleep(18)
        prepare()
        print("   mark:", mark_last(t))
        time.sleep(5)
        prepare()
        print("   now:", statuses().get(t, ["absent"]))
    print("=== done")
