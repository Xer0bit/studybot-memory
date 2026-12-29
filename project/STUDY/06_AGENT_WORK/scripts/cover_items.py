#!/usr/bin/env python3
"""Mark Blackboard Ultra content items completed via the cmd.json controller.

Ultra's state machine: an item must be OPENED (real click from the tree) to flip
Not started -> Started, then the status button flips Started -> Completed.
Containers roll up by themselves, so only leaves are touched.
"""
import json
import subprocess
import sys
import time

REMOTE = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD = f"{REMOTE}/cmd.json"
STATE = f"{REMOTE}/state.json"
RES = f"{REMOTE}/js-result.json"


def send(cmd, wait=6):
    json.dump(cmd, open(CMD, "w"))
    time.sleep(wait)


def read_state(wait=8):
    json.dump({"op": "read"}, open(CMD, "w"))
    time.sleep(wait)
    return json.load(open(STATE)).get("text", "")


def js(script, wait=6):
    open(RES, "w").close()
    json.dump({"op": "js", "script": script}, open(CMD, "w"))
    time.sleep(wait)
    try:
        v = json.loads(open(RES).read())
        return json.loads(v) if isinstance(v, str) and v.startswith('"') else v
    except Exception:
        return None


def expand():
    js('''const rows=[...document.querySelectorAll("button,a")]'''
       '''.filter(e=>/^Course content$/i.test((e.innerText||"").trim()));'''
       '''if(rows.length) rows[0].click(); return "x";''', 9)
    for _ in range(3):
        got = js('''let n=0;document.querySelectorAll('''
                 ''''button[aria-controls^="folder-contents-"][aria-expanded="false"]')'''
                 '''.forEach(b=>{b.click();n++;}); return n;''', 6)
        if not got:
            break


def statuses():
    raw = js('''const b=[...document.querySelectorAll("button")].filter(e=>'''
             '''/^Status for /.test(e.getAttribute("aria-label")||""));'''
             '''return b.map(e=>e.getAttribute("aria-label").replace("Status for ","")).join("~~");''', 7)
    if not raw:
        return {}
    return dict(x.rsplit(": ", 1) for x in raw.split("~~") if ": " in x)


def open_item(title):
    """Click the item's title in the tree so Ultra registers a view."""
    return js(json.dumps(
        '''const t=arguments0;'''
    ).replace("arguments0", json.dumps(title)) if False else
        f'''const t={json.dumps(title)};'''
        '''const a=[...document.querySelectorAll("a,button,[role=link]")]'''
        '''.find(e=>(e.innerText||"").trim()===t);'''
        '''if(!a) return "notfound"; a.click(); return "opened";''', 20)


def mark(title):
    """Click the status button for a title, whatever its current state."""
    return js(f'''const t={json.dumps(title)};'''
              '''const b=[...document.querySelectorAll("button")]'''
              '''.find(e=>(e.getAttribute("aria-label")||"").startsWith("Status for "+t));'''
              '''if(!b) return "nobutton"; b.click(); return "marked";''', 7)


def cover(course_id, targets):
    print(f"=== {course_id}")
    send({"op": "goto", "url": f"https://bb.uhasselt.be/ultra/courses/{course_id}/outline"}, 18)
    read_state(8)
    for title in targets:
        print(f"  {title}:")
        send({"op": "goto", "url": f"https://bb.uhasselt.be/ultra/courses/{course_id}/outline"}, 17)
        read_state(7)
        expand()
        st = statuses()
        cur = st.get(title, "absent")
        print(f"    before: {cur}")
        if cur == "Completed":
            print("    already done")
            continue
        res = open_item(title)
        print(f"    open: {res}")
        send({"op": "goto", "url": f"https://bb.uhasselt.be/ultra/courses/{course_id}/outline"}, 17)
        read_state(7)
        expand()
        res = mark(title)
        print(f"    mark: {res}")
        send({"op": "goto", "url": f"https://bb.uhasselt.be/ultra/courses/{course_id}/outline"}, 16)
        read_state(7)
        expand()
        after = statuses().get(title, "absent")
        print(f"    after: {after}")


if __name__ == "__main__":
    cid = sys.argv[1]
    titles = sys.argv[2:]
    cover(cid, titles)
