#!/usr/bin/env python3
"""Complete the BI 'Evaluation submodule 1' survey (27 pages, 7-point scales).

Answers are the student's opinion, not facts: this picks a consistent mildly
positive rating (6 of 7 by default) and logs the adjective pair on each page so
the choice is auditable and easy to redo differently.
"""
import json
import time

R = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD, RES = f"{R}/cmd.json", f"{R}/js-result.json"

# Adjectives that mean the LOW end of the scale is the positive one. When the
# high pole is one of these, the answers must be flipped, otherwise a fixed
# position silently records a negative opinion on reversed items.
POSITIVE = {
    "enjoyable", "understandable", "creative", "easy to learn", "valuable",
    "useful", "interesting", "good", "clear", "satisfying", "relevant",
    "effective", "well organised", "well-organized", "stimulating", "helpful",
    "motivating", "logical", "coherent", "structured", "pleasant",
}


def is_positive(label):
    t = label.lower()
    for word in POSITIVE:
        if word in t:
            return True
    return False


def pick_index(lo, hi):
    """Index of a mildly positive option regardless of scale direction."""
    if is_positive(lo) and not is_positive(hi):
        return 1          # positive word sits at position 1
    if is_positive(hi) and not is_positive(lo):
        return 5          # positive word sits at position 7
    return 5              # unknown pairing: default to high end



def js(script, wait=7):
    open(RES, "w").close()
    json.dump({"op": "js", "script": script}, open(CMD, "w"))
    time.sleep(wait)
    try:
        v = json.loads(open(RES).read())
        return json.loads(v) if isinstance(v, str) and v.startswith('"') else v
    except Exception:
        return None


def page_info():
    return js(r"""
const r=[...document.querySelectorAll("input[type=radio]")];
const labs=r.map(x=>((x.closest("label")||{innerText:""}).innerText||"").replace(/\n+/g," ").trim());
const pg=(document.body.innerText.match(/Page (\d+) of (\d+)/)||[]).slice(1).join("/");
const done=[...document.querySelectorAll("input[type=radio]")].some(x=>x.checked);
return JSON.stringify({pg:pg, lo:labs[0]||"", hi:labs[labs.length-1]||"", n:labs.length, done:done});
""", 7)


def answer(idx):
    return js("const r=[...document.querySelectorAll('input[type=radio]')];"
              "if(r.length<=%d) return 'too few';"
              "const lab=r[%d].closest('label');(lab||r[%d]).click();"
              "return r[%d].checked ? 'picked' : 'failed';" % (idx, idx, idx, idx), 4)


def advance():
    return js(r"""
const b=[...document.querySelectorAll("button")].filter(e=>e.offsetParent!==null);
const cont=b.find(e=>/^continue$/i.test((e.innerText||"").trim()));
if(cont){cont.click();return "continue";}
const nx=b.find(e=>/^next$/i.test((e.innerText||"").trim()));
if(nx){nx.click();return "next";}
return "none";
""", 5)


if __name__ == "__main__":
    log = []
    for i in range(1, 32):
        info = page_info()
        try:
            d = json.loads(info) if isinstance(info, str) else {}
        except Exception:
            d = {}
        pg = d.get("pg", "?")
        idx = pick_index(d.get("lo", ""), d.get("hi", ""))
        print(f"page {pg}: {d.get('lo','?')} .. {d.get('hi','?')} -> idx {idx}")
        if d.get("pg", "").startswith("27"):
            a = answer(idx)
            print("   final:", a)
            log.append({"page": pg, "lo": d.get("lo"), "hi": d.get("hi"), "pick": a})
            break
        a = answer(idx)
        n = advance()
        log.append({"page": pg, "lo": d.get("lo"), "hi": d.get("hi"), "pick": a, "nav": n})
        print(f"   {a} -> {n}")
        if n == "none":
            print("   no nav button, stopping")
            break
    json.dump(log, open("/home/xer0bit/Desktop/StudyBot/STUDY/06_AGENT_WORK/eval1_log.json", "w"), indent=1)
    print("=== done, pages:", len(log))
