#!/usr/bin/env python3
"""Retake the BI 'Evaluation submodule 1' survey with per-page answers.

The scale direction flips between pages (1-Annoying .. 7-Enjoyable vs
1-Organized .. 7-Cluttered), so a positional default silently records a negative
opinion on the reversed items. This map names the positive end page by page.

Index legend for a 7-point page: 1 == "2", 5 == "6" (mildly positive, not fawning).
Page 27 shows only two options, so 0 == the first of them.
"""
import json
import time

R = "/home/xer0bit/Desktop/StudyBot/knowledge/remote"
CMD, RES = f"{R}/cmd.json", f"{R}/js-result.json"

# positive pole per page, transcribed from the survey itself
ANSWERS = {
    1: 5,   # Annoying .. Enjoyable            -> Enjoyable
    2: 5,   # Not understandable .. Understandable
    3: 1,   # Creative .. Dull                 -> Creative
    4: 1,   # Easy to learn .. Difficult       -> Easy
    5: 1,   # Valuable .. Inferior             -> Valuable
    6: 5,   # Boring .. Exciting               -> Exciting
    7: 5,   # Not interesting .. Interesting
    8: 5,   # Unpredictable .. Predictable
    9: 1,   # Fast .. Slow                     -> Fast (well paced)
    10: 5,  # Conventional .. Inventive
    11: 5,  # Obstructive .. Supportive
    12: 1,  # Good .. Bad                      -> Good
    13: 5,  # Complicated .. Easy              -> Easy
    14: 5,  # Unlikable .. Pleasing
    15: 5,  # Usual .. Leading edge
    16: 5,  # Unpleasant .. Pleasant
    17: 1,  # Secure .. Not secure             -> Secure
    18: 1,  # Motivating .. Demotivating       -> Motivating
    19: 1,  # Meets expectations .. Does not   -> Meets
    20: 5,  # Inefficient .. Efficient
    21: 1,  # Clear .. Confusing               -> Clear
    22: 5,  # Impractical .. Practical
    23: 1,  # Organized .. Cluttered           -> Organized
    24: 1,  # Attractive .. Unattractive       -> Attractive
    25: 1,  # Friendly .. Unfriendly           -> Friendly
    26: 5,  # Conservative .. Innovative
    27: 1,  # attention check: instruction says select "2", which is index 1
}


def js(script, wait=7):
    open(RES, "w").close()
    json.dump({"op": "js", "script": script}, open(CMD, "w"))
    time.sleep(wait)
    try:
        v = json.loads(open(RES).read())
        return json.loads(v) if isinstance(v, str) and v.startswith('"') else v
    except Exception:
        return None


def page():
    return js('return (document.body.innerText.match(/Page (\\d+) of (\\d+)/)||[]).slice(1).join("/");', 6)


def answer(idx):
    return js("const r=[...document.querySelectorAll('input[type=radio]')];"
              "if(r.length<=%d) return 'only '+r.length+' opts';"
              "const lab=r[%d].closest('label');(lab||r[%d]).click();"
              "return r[%d].checked ? 'ok' : 'no';" % (idx, idx, idx, idx), 4)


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
    seen = []
    for _ in range(40):
        p = page() or ""
        try:
            n = int(p.split("/")[0])
        except Exception:
            print("cannot read page:", p)
            break
        idx = ANSWERS.get(n, 5)
        a = answer(idx)
        print(f"page {n}: idx {idx} -> {a}")
        seen.append(n)
        if n >= 27:
            break
        nv = advance()
        if nv == "none":
            print("no nav control")
            break
    print("pages visited:", len(seen), sorted(seen))
