#!/usr/bin/env python3
"""Drives headless Chrome over its DevTools protocol: loads a page, then scrolls, clicks, waits, takes
screenshots and lists cookies, in the order given. Used for docs/findings/2026-12-28-youtube-videos-on-readme-and-site.md.

usage: 2026-12-28-chrome_page.py URL OUT_PREFIX WIDTHxHEIGHT [step ...]
steps: wait:SECONDS      let the page run
       scroll:Y          scroll the page to Y pixels from its top
       click:X,Y         a mouse click at that point of the window (it reaches a player inside an <iframe>)
       shot:NAME         a screenshot of the window, written to OUT_PREFIX-NAME.png; NAME+full takes the whole page
       eval:JAVASCRIPT   print the value of an expression
       cookies           print every cookie the browser holds, as "domain name"

It needs Google Chrome on PATH and the Python package websocket-client. Chrome starts with a new, empty profile
each time, and with its sound off.
"""
import base64, json, os, shutil, subprocess, sys, tempfile, time, urllib.request
import websocket

url, prefix, size = sys.argv[1:4]
steps = sys.argv[4:]
w, h = (int(n) for n in size.split("x"))
port = 9333
profile = tempfile.mkdtemp(prefix="cdp-profile-")
chrome = subprocess.Popen(
    ["google-chrome", "--headless=new", f"--remote-debugging-port={port}", f"--user-data-dir={profile}",
     "--remote-allow-origins=*", "--no-first-run", "--hide-scrollbars", "--mute-audio",
     f"--window-size={w},{h}", "about:blank"],
    stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    for _ in range(50):
        try:
            targets = json.load(urllib.request.urlopen(f"http://127.0.0.1:{port}/json"))
            break
        except Exception:
            time.sleep(0.2)
    page = next(t for t in targets if t["type"] == "page")
    ws = websocket.create_connection(page["webSocketDebuggerUrl"], timeout=60)
    n = 0
    def call(method, **params):
        global n
        n += 1
        ws.send(json.dumps({"id": n, "method": method, "params": params}))
        while True:
            m = json.loads(ws.recv())
            if m.get("id") == n:
                if "error" in m:
                    print("error", method, m["error"])
                return m.get("result", {})
    def pump(seconds):
        end = time.time() + seconds
        ws.settimeout(0.5)
        while time.time() < end:
            try:
                ws.recv()
            except websocket.WebSocketTimeoutException:
                pass
        ws.settimeout(60)
    call("Page.enable"); call("Network.enable")
    call("Emulation.setDeviceMetricsOverride", width=w, height=h, deviceScaleFactor=1, mobile=False)
    call("Page.navigate", url=url)
    for step in steps:
        kind, _, arg = step.partition(":")
        if kind == "wait":
            pump(float(arg))
        elif kind == "click":
            x, y = (float(v) for v in arg.split(","))
            for t in ("mouseMoved", "mousePressed", "mouseReleased"):
                call("Input.dispatchMouseEvent", type=t, x=x, y=y, button="left" if t != "mouseMoved" else "none",
                     clickCount=0 if t == "mouseMoved" else 1)
        elif kind == "scroll":
            call("Runtime.evaluate", expression=f"window.scrollTo(0, {arg})")
        elif kind == "eval":
            r = call("Runtime.evaluate", expression=arg, returnByValue=True)
            print("eval:", json.dumps(r.get("result", {}).get("value")))
        elif kind == "shot":
            full = arg.endswith("+full")
            name = arg.removesuffix("+full")
            params = {"format": "png"}
            if full:
                params["captureBeyondViewport"] = True
                m = call("Page.getLayoutMetrics")["cssContentSize"]
                params["clip"] = {"x": 0, "y": 0, "width": m["width"], "height": m["height"], "scale": 1}
            data = call("Page.captureScreenshot", **params)["data"]
            out = f"{prefix}-{name}.png"
            open(out, "wb").write(base64.b64decode(data))
            print("shot:", out)
        elif kind == "cookies":
            cs = call("Network.getAllCookies").get("cookies", [])
            print("cookies:", sorted({f'{c["domain"]} {c["name"]}' for c in cs}))
finally:
    chrome.terminate()
    chrome.wait()
    for _ in range(10):  # Chrome's other processes may still be writing to the profile for a moment
        shutil.rmtree(profile, ignore_errors=True)
        if not os.path.exists(profile):
            break
        time.sleep(0.3)
