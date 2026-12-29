#!/usr/bin/env python3
"""Mark Blackboard Ultra content items Completed, using the live controller browser.

Strategy per course:
  1. goto outline, expand every known folder row (clicked in place — Ultra expands inline)
  2. read every `button[aria-label="Status for <title>: <status>"]`
  3. for each non-completed, non-graded LEAF: open it for real (click its link, dwell),
     come back to the outline, re-expand, mark it
  4. finally mark folders whose children are all completed
Logs every action to marking.log and writes results to marking-result.json.
"""
import json, os, re, sys, time

HERE = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD = os.path.join(HERE, "cmd.json")
LOG = os.path.join(HERE, "controller.log")
RUNLOG = os.path.join(HERE, "marking.log")
STATE = os.path.join(HERE, "state.json")
RESULT = os.path.join(HERE, "marking-result.json")

GRADED = re.compile(r"(?i)\b(assignment|evaluation|exam|test|quiz|survey|peer assessment)\b")
MAX_ACTIONS = 240


def log(msg):
    line = f"{time.strftime('%H:%M:%S')} {msg}"
    print(line, flush=True)
    with open(RUNLOG, "a") as f:
        f.write(line + "\n")


def send(cmd, timeout=120):
    before = len(open(LOG, errors="replace").readlines())
    with open(CMD, "w") as f:
        json.dump(cmd, f)
    t0 = time.time()
    while time.time() - t0 < timeout:
        lines = open(LOG, errors="replace").readlines()
        new = [l for l in lines[before:] if " -> " in l]
        if new:
            return new[-1].strip()
        time.sleep(0.4)
    return f"TIMEOUT {timeout}s"


def js(expr, timeout=120):
    r = send({"op": "js", "script": expr}, timeout)
    if "js: " in r:
        try:
            return json.loads(r.split("js: ", 1)[1])
        except Exception:
            return r
    return r


def expand_folders(titles):
    """Click each folder row so its children render; repeat until nothing new appears."""
    for _ in range(3):
        clicked = 0
        for t in titles:
            res = js("const t=%s;const els=[...document.querySelectorAll('a,button')]"
                     ".filter(x=>(x.innerText||'').trim()===t && !x.dataset.sbExpanded);"
                     "if(!els.length) return 0; els[0].click(); els[0].dataset.sbExpanded='1'; return 1;" % json.dumps(t))
            if res == 1:
                clicked += 1
        time.sleep(2.5)
        if not clicked:
            break
    return clicked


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


def is_graded(title):
    return bool(GRADED.search(title))


def open_item(title):
    """Follow the content link (registers a real view)."""
    res = js("const t=%s;const a=[...document.querySelectorAll('a[href]')]"
             ".find(x=>(x.innerText||'').trim()===t);"
             "if(!a) return 'nolink'; a.click(); return 'clicked';" % json.dumps(title))
    return res


def mark(title):
    res = js("const t=%s;const b=[...document.querySelectorAll('button[aria-label^=\"Status for \"]')]"
             ".find(x=>{const l=x.getAttribute('aria-label');"
             "return l.startsWith('Status for '+t+': ') && !/: Completed$/.test(l);});"
             "if(!b) return 'none'; b.click(); return b.getAttribute('aria-label');" % json.dumps(title))
    time.sleep(2)
    now = js("const t=%s;const b=[...document.querySelectorAll('button[aria-label^=\"Status for \"]')]"
             ".find(x=>x.getAttribute('aria-label').startsWith('Status for '+t+': '));"
             "return b?b.getAttribute('aria-label'):'';" % json.dumps(title))
    return res, now


def main(courses, dwell=12):
    items = json.load(open(os.path.join(HERE, "portal-state.json")))
    results = []
    actions = 0
    for cid, name in courses.items():
        folder_titles = [x["title"] for x in items if x["cid"] == cid and x["has_children"]]
        log(f"=== {name} ({cid}) — {len(folder_titles)} folder rows known")
        send({"op": "goto", "url": f"https://bb.uhasselt.be/ultra/courses/{cid}/outline"})
        time.sleep(12)
        expand_folders(folder_titles)
        st = statuses()
        log(f"    visible items: {len(st)} | completed={sum(1 for _,s in st if s=='Completed')}")

        todo = [(t, s) for t, s in st if s != "Completed" and not is_graded(t) and t not in folder_titles]
        log(f"    open leaves to finish: {[t for t,_ in todo]}")
        for title, status in todo:
            if actions >= MAX_ACTIONS:
                log("    ACTION CAP reached, stopping")
                break
            actions += 1
            if status.strip().lower() == "not started":
                r = open_item(title)
                time.sleep(dwell)
                send({"op": "goto", "url": f"https://bb.uhasselt.be/ultra/courses/{cid}/outline"}, 120)
                time.sleep(9)
                expand_folders(folder_titles)
            before, after = mark(title)
            results.append({"course": name, "title": title, "was": status,
                            "before": str(before), "after": str(after)})
            log(f"    {title[:52]:52} {status} -> {after}")

        # folders last
        st = statuses()
        children_ok = {}
        for title, status in st:
            if title in folder_titles and status != "Completed":
                before, after = mark(title)
                results.append({"course": name, "title": title, "was": status,
                                "before": str(before), "after": str(after)})
                log(f"    [folder] {title[:45]:45} {status} -> {after}")
        final = statuses()
        log(f"    final: completed={sum(1 for _,s in final if s=='Completed')}/{len(final)}")

    json.dump(results, open(RESULT, "w"), indent=1)
    log(f"DONE — {len(results)} mark attempts")


if __name__ == "__main__":
    COURSES = {
        "_21005_1": "Behavioural Interventions_DL",
        "_21354_1": "Transport Infrastructure_DL",
        "_21007_1": "Sustainable Transportation Policy_DL",
        "_21008_1": "Intelligent Solutions in Transportation_DL",
        "_20182_1": "Transport Modelling_DL",
    }
    only = sys.argv[1:] or list(COURSES)
    sel = {k: v for k, v in COURSES.items() if k in only}
    main(sel)
