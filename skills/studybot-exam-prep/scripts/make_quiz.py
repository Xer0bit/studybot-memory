#!/usr/bin/env python3
"""Build practice question banks from study notes, deterministic, with a source for every answer.

usage: make_quiz.py <notes_root> <course_label> <out_dir> [--seed N]
Reads every *.md under <notes_root>/**/notes. Produces <out_dir>/<label>.md (student copy, answers at the end)
and <label>.json (machine copy). No LLM: every question is cut from a sentence that exists in the notes.
"""
import re, sys, json, random, pathlib

STOP = {'important','combined with','awareness','knowledge','important and changeable','answer','example','note','warning','definition','remember','exam','whole','total','totals'}

def sentences(text):
    text = re.sub(r"\s+", " ", text)
    return re.split(r"(?<=[.!?])\s+(?=[A-Z`*(])", text)

def parse(path):
    heading, out = "", []
    for line in path.read_text(errors="ignore").splitlines():
        if line.startswith("#"):
            heading = line.lstrip("# ").strip(); continue
        if not line.strip() or line.startswith("|") or line.startswith("```") or line.startswith("**Source") or line.startswith("**Use") or line.startswith("**Course"):
            continue
        clean = re.sub(r"^\s*[-*\d.]+\s+", "", line)
        for s in sentences(clean):
            out.append((heading, s.strip()))
    return out

def build(root, label, seed=7):
    rnd = random.Random(seed)
    items, terms = [], set()
    for f in sorted(pathlib.Path(root).glob("**/notes/*.md")):
        for h, s in parse(f):
            if len(s) < 40 or len(s) > 260: continue
            for m in re.finditer(r"\*\*([^*]{3,45})\*\*", s):
                term = m.group(1).strip().rstrip(".,:;")
                w = term.split()
                if len(w) > 5 or (len(w) == 1 and len(term) < 8) or re.search(r"\d", term): continue
                if term.lower() in STOP or term[0].isupper() and len(w) == 1 and False: continue
                terms.add(term)
                items.append({"term": term, "sentence": s, "src": f"{f.name} > {h}"})
    terms = sorted(terms)
    qs, seen = [], set()
    for it in items:
        key = (it["term"].lower(), it["src"])
        if key in seen: continue
        seen.add(key)
        stem = it["sentence"].replace(f"**{it['term']}**", "_____")
        stem = re.sub(r"\*\*([^*]+)\*\*", r"\1", stem)
        if stem.lstrip().startswith("_____:") or stem.lstrip().startswith("_____ ("): continue
        if stem.count("_____") != 1 or len(stem.replace("_____", "").strip()) < 25: continue
        pool = [t for t in terms if t.lower() != it["term"].lower() and len(t.split()) == len(it["term"].split()) and abs(len(t) - len(it["term"])) < 14 and t.lower() not in it["sentence"].lower()]
        if len(pool) < 3: continue
        opts = rnd.sample(pool, 3) + [it["term"]]
        rnd.shuffle(opts)
        qs.append({"q": stem, "options": opts, "answer": "ABCD"[opts.index(it["term"])], "src": it["src"]})
    rnd.shuffle(qs)
    return qs

def write(qs, label, out):
    out = pathlib.Path(out); out.mkdir(parents=True, exist_ok=True)
    (out / f"{label}.json").write_text(json.dumps(qs, indent=1))
    md = [f"# {label}: practice bank ({len(qs)} questions)", "",
          "Closed-book drill. Answer first, then check the key. Every answer names the note it came from.", ""]
    for i, q in enumerate(qs, 1):
        md.append(f"**{i}.** {q['q']}")
        for k, o in zip("ABCD", q["options"]): md.append(f"   - {k}. {o}")
        md.append("")
    md += ["---", "## Answer key", ""]
    for i, q in enumerate(qs, 1): md.append(f"{i}. {q['answer']}  ({q['src']})")
    (out / f"{label}.md").write_text("\n".join(md) + "\n")

if __name__ == "__main__":
    root, label, out = sys.argv[1:4]
    seed = int(sys.argv[sys.argv.index("--seed") + 1]) if "--seed" in sys.argv else 7
    qs = build(root, label, seed); write(qs, label, out)
    print(f"{label}: {len(qs)} questions")
