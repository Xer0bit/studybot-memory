"""Minimal CDP helper for the user's Brave on 127.0.0.1:9222.

Usage (run with a venv that has websocket-client + requests):
    from cdp import conn
    cmd, js, shot = conn()
    cmd("Page.navigate", url="https://bb.uhasselt.be/ultra/courses/<id>/outline")
    js("document.body.innerText")
    shot("/tmp/x.png")   # then view it with vision_analyze

Attaches to the first bb.uhasselt.be page target. Rebuild the venv if the
scratch dir was pruned: python3 -m venv venvN && ./venvN/bin/pip install
websocket-client requests
"""
import json, time, base64
import requests, websocket


def conn(host="http://127.0.0.1:9222"):
    pages = [p for p in requests.get(host + "/json/list", timeout=8).json()
             if p.get("type") == "page" and "bb.uhasselt" in p.get("url", "")]
    ws = websocket.create_connection(pages[0]["webSocketDebuggerUrl"], timeout=60,
                                     max_size=100 * 1024 * 1024)
    state = {"i": 0}

    def cmd(method, **params):
        state["i"] += 1
        ws.send(json.dumps({"id": state["i"], "method": method, "params": params}))
        while True:
            msg = json.loads(ws.recv())
            if msg.get("id") == state["i"]:
                return msg.get("result", msg)

    def js(expr):
        r = cmd("Runtime.evaluate", expression=expr, returnByValue=True, awaitPromise=True)
        return r["result"].get("value")

    def shot(path):
        open(path, "wb").write(base64.b64decode(cmd("Page.captureScreenshot", format="png")["data"]))

    return cmd, js, shot
