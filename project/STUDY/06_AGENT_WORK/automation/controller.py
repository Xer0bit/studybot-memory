"""Keeps one Firefox open on the StudyBot profile and runs one command at a time from cmd.json.

Commands (written as JSON into knowledge/remote/cmd.json, one at a time):
  {"op": "read"}                      record the current page (URL, title, text, links) into state.json
  {"op": "goto", "url": "..."}        load a bb.uhasselt.be address
  {"op": "click", "text": "..."}      click the first visible link or button whose text matches exactly
Every command and its result is appended to controller.log. Anything outside bb.uhasselt.be is refused.
"""
import json, os, time, traceback
from urllib.parse import urlparse
from selenium import webdriver
from selenium.webdriver.firefox.service import Service
from selenium.webdriver.firefox.options import Options

HERE = os.path.dirname(os.path.abspath(__file__))
PROFILE = "/home/xer0bit/Desktop/StudyBot/browser-profile/login-copy"
FIREFOX = "/snap/firefox/current/usr/lib/firefox/firefox"
CMD, STATE, LOG = (os.path.join(HERE, n) for n in ("cmd.json", "state.json", "controller.log"))
MAX_COMMANDS = 500

def log(msg):
    with open(LOG, "a") as f:
        f.write(f"{time.strftime('%H:%M:%S')} {msg}\n")

def on_portal(url):
    p = urlparse(url)
    return p.scheme == "https" and p.hostname == "bb.uhasselt.be"

def snapshot(d):
    text = d.execute_script("return document.body ? document.body.innerText : ''") or ""
    links = d.execute_script("""return Array.from(document.querySelectorAll('a[href], button')).slice(0, 120)
        .map(e => ({text: (e.innerText || e.getAttribute('aria-label') || '').trim().slice(0, 100),
                    href: e.href || ''})).filter(x => x.text);""")
    state = {"url": d.current_url, "title": d.title, "text": text[:3000], "links": links}
    with open(STATE, "w") as f:
        json.dump(state, f, indent=1)
    return state

def run(d, cmd):
    op = cmd.get("op")
    if op == "open":
        title = cmd.get("title", "")
        before = d.current_url
        ok = d.execute_script("""const t = arguments[0];
            const a = Array.from(document.querySelectorAll('a'))
              .find(x => (x.innerText || '').trim() === t);
            if (!a) return false; a.click(); return a.href;""", title)
        if not ok:
            return f"open: no content link named '{title}'"
        time.sleep(6)
        if not on_portal(d.current_url):
            d.back(); time.sleep(3)
            return f"refused: opening '{title}' left the portal"
        s = snapshot(d)
        return f"opened '{title}': {s['url'][:100]} | {s['title']}"
    if op == "marks":
        rows = d.execute_script("""return Array.from(document.querySelectorAll('button[aria-label^="Status for "]'))
            .map(b => b.getAttribute('aria-label'));""") or []
        with open(os.path.join(HERE, "marks.txt"), "w") as fh:
            fh.write("\n".join(rows))
        return f"marks: {len(rows)} status buttons"
    if op == "mark":
        title = cmd.get("title", "")
        btn = d.execute_script("""const t = arguments[0];
            const b = Array.from(document.querySelectorAll('button[aria-label^="Status for "]'))
              .find(x => { const l = x.getAttribute('aria-label'); return l.startsWith('Status for ' + t + ': ') && !/: Completed$/.test(l); });
            if (!b) return null; b.click(); return b.getAttribute('aria-label');""", title)
        if btn is None:
            return f"no change for '{title}' (already Completed or not found)"
        time.sleep(3)
        now = d.execute_script("""const t = arguments[0];
            const b = Array.from(document.querySelectorAll('button[aria-label^="Status for "]'))
              .find(x => x.getAttribute('aria-label').startsWith('Status for ' + t + ': '));
            return b ? b.getAttribute('aria-label') : '';""", title)
        return f"mark '{title}': before '{btn}' -> now '{now}'"
    if op == "frames":
        out = []
        d.switch_to.default_content()
        n = len(d.find_elements("css selector", "iframe"))
        out.append(f"iframes: {n}")
        for i in range(min(n, 8)):
            try:
                d.switch_to.default_content()
                f = d.find_elements("css selector", "iframe")[i]
                d.switch_to.frame(f)
                t = d.execute_script("return document.body ? document.body.innerText : ''") or ""
                out.append(f"frame {i} text={len(t)} :: {t[:300]!r}")
            except Exception as e:
                out.append(f"frame {i} error {e}")
        d.switch_to.default_content()
        with open(os.path.join(HERE, "frames.txt"), "w") as fh: fh.write("\n".join(out))
        return out[0]
    if op == "js":
        res = d.execute_script(cmd.get("script", "return null"))
        with open(os.path.join(HERE, "js-result.json"), "w") as fh:
            json.dump(res, fh)
        s = snapshot(d)
        return f"js: wrote {len(json.dumps(res))} bytes | {s['url'][:60]}"
    if op == "scroll":
        d.execute_script("window.scrollBy(0, arguments[0]);", int(cmd.get("px", 800)))
        time.sleep(1)
        s = snapshot(d)
        return f"scroll {cmd.get('px')}: {len(s['text'])} chars"
    if op == "shot":
        path = cmd.get("path") or os.path.join(HERE, "shot.png")
        d.save_screenshot(path)
        s = snapshot(d)
        return f"shot: {path} | {s['url'][:80]}"
    if op == "read":
        s = snapshot(d)
        return f"read: {s['url']} | {s['title']} | {len(s['links'])} controls"
    if op == "cookies":
        cookies = d.get_cookies()
        with open(os.path.join(HERE, "cookies.json"), "w") as fh:
            json.dump(cookies, fh)
        return f"cookies: {len(cookies)} saved"
    if op == "goto":
        url = cmd.get("url", "")
        if not on_portal(url):
            return f"refused: {url} is outside bb.uhasselt.be"
        d.get(url)
        time.sleep(4)
        s = snapshot(d)
        return f"goto: {s['url']} | {s['title']}"
    if op == "click":
        text = cmd.get("text", "")
        els = d.find_elements("xpath", "//a[@href] | //button")
        for e in els:
            if e.is_displayed() and (e.text or "").strip() == text:
                href = e.get_attribute("href") or ""
                if href and not href.startswith("javascript:") and not on_portal(href):
                    return f"refused: '{text}' leads to {href}, outside bb.uhasselt.be"
                before = d.current_url
                handles_before = set(d.window_handles)
                e.click()
                time.sleep(4)
                if set(d.window_handles) != handles_before:
                    d.switch_to.window(list(set(d.window_handles) - handles_before)[0])
                    time.sleep(2)
                if not on_portal(d.current_url):
                    d.back(); time.sleep(3)
                    return f"refused: clicking '{text}' left the portal (went back to {before})"
                s = snapshot(d)
                return f"clicked '{text}': now {s['url']} | {s['title']}"
        return f"no visible control named '{text}'"
    return f"unknown op {op}"

def main():
    opts = Options()
    opts.binary_location = FIREFOX
    opts.add_argument("-profile"); opts.add_argument(PROFILE); opts.add_argument("--no-remote")
    d = webdriver.Firefox(options=opts, service=Service("/snap/bin/geckodriver", port=4444))
    log("browser opened on the StudyBot profile")
    d.get("https://bb.uhasselt.be/ultra/course"); time.sleep(4)
    snapshot(d)
    done = 0
    while done < MAX_COMMANDS:
        if os.path.exists(CMD):
            with open(CMD) as f:
                raw = f.read().strip()
            os.remove(CMD)
            if raw:
                done += 1
                try:
                    result = run(d, json.loads(raw))
                except Exception as e:
                    result = f"error: {e}"
                    log(traceback.format_exc())
                log(f"[{done}] {raw} -> {result}")
                print(result, flush=True)
        time.sleep(1)
    log("command limit reached; browser left open")

if __name__ == "__main__":
    main()
