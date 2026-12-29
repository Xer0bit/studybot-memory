#!/usr/bin/env python3
"""Mark Ultra content items Completed by DOM position (the only stable key in this SPA).

For every non-completed, non-graded item:
  1. click the row's title element -> the item really opens (Not started becomes Started)
  2. dwell so Blackboard registers the view
  3. re-open the outline, re-expand, click the row's status pill -> Completed
Containers are reported but never clicked (Ultra completes them from their children).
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

STATUS_JS = ("return [...document.querySelectorAll('button[aria-label^=\"Status for \"]')]"
             ".map(b=>({label:b.getAttribute('aria-label'),"
             " row: !!b.closest('div[class*=\"contentItemComponent\"]')}))")


def log(msg):
    line = f"{time.strftime('%H:%M:%S')} {msg}"
    print(line, flush=True)
    open(RUNLOG, "a").write(line + "\n")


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
        return {"_error": r[:160]}
    try:
        return json.load(open(JSR))
    except Exception as e:
        return {"_error": f"read:{e}"}


def prepare(cid, dwell=14):
    send({"op": "goto", "url": OUTLINE.format(cid=cid)})
    time.sleep(dwell)
    js("const e=[...document.querySelectorAll('a,button')].find(x=>(x.innerText||'').trim()==='Course content');"
       "if(!e) return 'nf'; e.click(); return 'ok';")
    time.sleep(4)
    for _ in range(10):
        n = js("const b=[...document.querySelectorAll('button[aria-controls^=\"folder-contents-\"][aria-expanded=\"false\"]')];"
               "b.forEach(x=>x.click()); return b.length;")
        time.sleep(2)
        if not isinstance(n, int) or n == 0:
            break
    time.sleep(2)


def labels():
    res = js(STATUS_JS)
    if not isinstance(res, list):
        return []
    out = []
    for i, x in enumerate(res):
        m = re.match(r"Status for (.*): (.*)$", x.get("label", ""))
        if m:
            out.append({"idx": i, "title": m.group(1), "state": m.group(2), "row": x.get("row")})
    return out


def click_row(idx):
    return js("const bs=[...document.querySelectorAll('button[aria-label^=\"Status for \"]')];"
              "const b=bs[%d]; if(!b) return 'nobtn';"
              "const row=b.closest('div[class*=\"contentItemComponent\"]'); if(!row) return 'norow';"
              "const t=row.querySelector('button[id], a[id], a[href]') || row.querySelector('a,button');"
              "if(!t) return 'notitle'; t.click(); return (t.innerText||t.id||'').trim().slice(0,40);" % idx)


def click_status(idx):
    return js("const bs=[...document.querySelectorAll('button[aria-label^=\"Status for \"]')];"
              "const b=bs[%d]; if(!b) return 'nobtn'; b.click(); return b.getAttribute('aria-label');" % idx)


def state_of(title, items):
    hits = [x for x in items if x["title"] == title]
    return hits[-1]["state"] if hits else "?"


def run(selected, dwell=18, limit=60):
    results = []
    portal = json.load(open(os.path.join(HERE, "portal-state.json")))
    containers = {x["title"] for x in portal if x.get("has_children")}
    for cid, name in selected.items():
        log(f"=== {name}")
        prepare(cid)
        items = labels()
        todo = [x for x in items if x["state"] != "Completed"
                and not GRADED.search(x["title"])]
        log(f"    visible {len(items)} | completed {sum(1 for x in items if x['state']=='Completed')}"
            f" | to do {len(todo)}: {[x['title'] for x in todo]}")
        done = 0
        for item in todo[:limit]:
            title = item["title"]
            if title in containers:
                log(f"    skip container {title[:46]} (Ultra completes it from its children)")
                continue
            # pick the LAST occurrence of that title (deepest / most specific row)
            idx = [x["idx"] for x in items if x["title"] == title][-1]
            opened = click_row(idx)
            log(f"    open {title[:46]:46} [{opened}] state={item['state']}")
            time.sleep(dwell)
            prepare(cid, 12)
            now = labels()
            matches = [x["idx"] for x in now if x["title"] == title]
            if not matches:
                results.append({"course": name, "title": title, "was": item["state"],
                                "after": "row not found after open", "click": str(opened)[:60]})
                log(f"    MISS {title[:46]} — row not found after open")
                continue
            cur = state_of(title, now)
            if cur != "Completed":
                clicked = click_status(matches[-1])
                time.sleep(2.5)
                cur2 = state_of(title, labels())
            else:
                clicked, cur2 = "already", cur
            results.append({"course": name, "title": title, "was": item["state"], "after": cur2, "click": str(clicked)[:60]})
            log(f"    mark {title[:46]:46} {item['state']:11} -> {cur2}")
            if cur2 == "Completed":
                done += 1
        log(f"    completed now: {done}/{len(todo)} attempted")
        json.dump(results, open(RESULT, "w"), indent=1)
    log(f"DONE — {len(results)} attempts, {sum(1 for r in results if r['after']=='Completed')} completed")


if __name__ == "__main__":
    sel = {k: v for k, v in COURSES.items() if k in sys.argv[1:]} or COURSES
    run(sel)
