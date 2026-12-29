#!/usr/bin/env python3
"""Blackboard Ultra marker (probe + run modes) driving the live controller browser.

The controller writes every js() result to js-result.json, so results are never truncated.
"""
import json, os, re, sys, time

HERE = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD, LOG = os.path.join(HERE, "cmd.json"), os.path.join(HERE, "controller.log")
JSR = os.path.join(HERE, "js-result.json")
RUNLOG = os.path.join(HERE, "marking.log")
RESULT = os.path.join(HERE, "marking-result.json")
GRADED = re.compile(r"(?i)\b(assignment|evaluation|exam|test|quiz|survey)\b")
OUTLINE = "https://bb.uhasselt.be/ultra/courses/{cid}/outline"

COURSES = {
    "_21005_1": "Behavioural Interventions_DL",
    "_21354_1": "Transport Infrastructure_DL",
    "_21007_1": "Sustainable Transportation Policy_DL",
    "_21008_1": "Intelligent Solutions in Transportation_DL",
    "_20182_1": "Transport Modelling_DL",
}


def log(msg):
    line = f"{time.strftime('%H:%M:%S')} {msg}"
    print(line, flush=True)
    with open(RUNLOG, "a") as f:
        f.write(line + "\n")


def send(cmd, timeout=150):
    before = len(open(LOG, errors="replace").readlines())
    json.dump(cmd, open(CMD, "w"))
    t0 = time.time()
    while time.time() - t0 < timeout:
        lines = open(LOG, errors="replace").readlines()
        new = [l for l in lines[before:] if " -> " in l]
        if new:
            return new[-1].strip()
        time.sleep(0.4)
    return f"TIMEOUT {timeout}s"


def js(expr, timeout=150):
    r = send({"op": "js", "script": expr}, timeout)
    if "js: wrote" not in r:
        return {"_error": r[:200]}
    try:
        return json.load(open(JSR))
    except Exception as e:
        return {"_error": f"read:{e}"}


def prepare(cid, dwell=14):
    """Open the outline and expand the whole content tree."""
    send({"op": "goto", "url": OUTLINE.format(cid=cid)})
    time.sleep(dwell)
    js("const e=[...document.querySelectorAll('a,button')].find(x=>(x.innerText||'').trim()==='Course content');"
       "if(!e) return 'nf'; e.click(); return 'ok';")
    time.sleep(4)
    for _ in range(10):
        n = js("const b=[...document.querySelectorAll('button[aria-controls^=\"folder-contents-\"][aria-expanded=\"false\"]')];"
               "b.forEach(x=>x.click()); return b.length;")
        time.sleep(2.0)
        if not isinstance(n, int) or n == 0:
            break


def statuses():
    res = js("return Array.from(document.querySelectorAll('button[aria-label^=\"Status for \"]'))"
             ".map(b=>b.getAttribute('aria-label'))")
    out = []
    if isinstance(res, list):
        for label in res:
            m = re.match(r"Status for (.*): (.*)$", label)
            if m:
                out.append((m.group(1), m.group(2)))
    return out


def probe(cid):
    prepare(cid)
    st = statuses()
    log(f"probe {cid}: {len(st)} status buttons")
    target = next(((t, s) for t, s in st if s != "Completed" and not GRADED.search(t)), None)
    if not target:
        log("probe: nothing to test")
        return {"statuses": st}
    title, state = target
    log(f"probe target: {title!r} ({state})")
    clicked = js("const t=%s;const b=[...document.querySelectorAll('button[aria-label^=\"Status for \"]')]"
                 ".find(x=>x.getAttribute('aria-label')===('Status for '+t+': '+%s));"
                 "if(!b) return 'none'; b.click(); return 'clicked';" % (json.dumps(title), json.dumps(state)))
    time.sleep(2)
    after = js("return {body: document.body.innerText.slice(0,2500),"
               " labels: Array.from(document.querySelectorAll('button[aria-label^=\"Status for \"]'))"
               ".map(b=>b.getAttribute('aria-label')),"
               " menus: Array.from(document.querySelectorAll('[role=menu],[role=menuitem],li')).length};")
    out = {"target": title, "state": state, "click": clicked, "after": after}
    json.dump(out, open(os.path.join(HERE, "probe.json"), "w"), indent=1)
    log(f"probe written; labels now: {after.get('labels') if isinstance(after, dict) else after}")
    return out


def open_item(title):
    return js("const t=%s;const a=[...document.querySelectorAll('a[href]')]"
              ".find(x=>(x.innerText||'').trim()===t);"
              "if(!a) return 'nolink'; a.click(); return a.href||'clicked';" % json.dumps(title))


def mark(title, state):
    return js("const t=%s;const s=%s;"
              "const b=[...document.querySelectorAll('button[aria-label^=\"Status for \"]')]"
              ".find(x=>x.getAttribute('aria-label')===('Status for '+t+': '+s));"
              "if(!b) return 'none'; b.click(); return 'clicked';" % (json.dumps(title), json.dumps(state)))


def run(selected, dwell=14, cap=200):
    items = json.load(open(os.path.join(HERE, "portal-state.json")))
    folder_titles = {}
    for cid in selected:
        folder_titles[cid] = {x["title"] for x in items if x["cid"] == cid and x["has_children"]}
    results, actions = [], 0
    for cid, name in selected.items():
        log(f"=== {name}")
        prepare(cid, dwell)
        st = statuses()
        log(f"    items visible: {len(st)} | completed {sum(1 for _, s in st if s == 'Completed')}")
        todo = [(t, s) for t, s in st if s != "Completed" and not GRADED.search(t)]
        for title, state in todo:
            if actions >= cap:
                log("    cap reached")
                break
            actions += 1
            if state.strip().lower() != "started":
                open_item(title)
                time.sleep(10)
                prepare(cid, 10)
            mark(title, state)
            time.sleep(1.5)
            now = dict(statuses()).get(title, "?")
            results.append({"course": name, "title": title, "was": state, "now": now})
            log(f"    {title[:50]:50} {state:11} -> {now}")
        json.dump(results, open(RESULT, "w"), indent=1)
    log(f"DONE {len(results)} attempts")


if __name__ == "__main__":
    mode = sys.argv[1] if len(sys.argv) > 1 else "probe"
    if mode == "probe":
        cid = sys.argv[2] if len(sys.argv) > 2 else "_21354_1"
        print(json.dumps(probe(cid), indent=1)[:1500])
    else:
        sel = {k: v for k, v in COURSES.items() if k in sys.argv[2:]} or COURSES
        run(sel)
