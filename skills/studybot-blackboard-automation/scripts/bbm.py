import json, time, requests, websocket, base64, os, re, subprocess, sys
PORT=9223          # the port Brave was launched with
CID="_21005_1"     # course id

def conn():
    ps=[p for p in requests.get(f"http://127.0.0.1:{PORT}/json/list",timeout=8).json() if p.get("type")=="page" and "bb.uhasselt" in p.get("url","")]
    if not ps:
        ps=[p for p in requests.get(f"http://127.0.0.1:{PORT}/json/list",timeout=8).json() if p.get("type")=="page" and not p["url"].startswith("chrome")]
    ws=websocket.create_connection(ps[0]["webSocketDebuggerUrl"],timeout=60,max_size=100*1024*1024)
    st={"i":0}
    def cmd(m,**p):
        st["i"]+=1; ws.send(json.dumps({"id":st["i"],"method":m,"params":p}))
        while True:
            msg=json.loads(ws.recv())
            if msg.get("id")==st["i"]: return msg.get("result",msg)
    def js(e): return cmd("Runtime.evaluate",expression=e,returnByValue=True,awaitPromise=True)["result"].get("value")
    def shot(path):
        open(path,"wb").write(base64.b64decode(cmd("Page.captureScreenshot",format="png")["data"]))
    return cmd,js,shot
cmd,js,shot=conn()
OUT=f"https://bb.uhasselt.be/ultra/courses/{CID}/outline"
EXP="""(function(){const s='button[aria-label^="Learning Module"],button[aria-label^="Folder"],button[aria-label^="Open Folder"]';
 const b=[...document.querySelectorAll(s)].filter(x=>x.getAttribute('aria-expanded')!=='true');b.forEach(x=>x.click());return b.length;})()"""
def load():
    cmd("Page.navigate", url=OUT); time.sleep(10)
    for _ in range(10):
        if not js(EXP): break
        time.sleep(2.5)
def statuses():
    return json.loads(js("JSON.stringify([...document.querySelectorAll('button[aria-label^=\"Status for\"]')].map(b=>b.getAttribute('aria-label')))"))
def items():
    return json.loads(js("""JSON.stringify([...document.querySelectorAll('a')].filter(a=>a.href&&/\\/(file|document|assessment|link)\\//.test(a.href)).map(a=>[a.innerText.trim().slice(0,80),a.href]))"""))
def click(x,y):
    for ty in ("mouseMoved","mousePressed","mouseReleased"):
        cmd("Input.dispatchMouseEvent",type=ty,x=x,y=y,button="left",clickCount=1)
def start_attempt(aid):
    cmd("Page.navigate", url=f"https://bb.uhasselt.be/ultra/courses/{CID}/assessment/{aid}/overview?courseId={CID}"); time.sleep(9)
    r=js("""(function(){const b=[...document.querySelectorAll('button,a')].find(x=>/Start attempt|Continue attempt/i.test(x.innerText)); if(!b) return 'nf'; b.click(); return b.innerText;})()""")
    time.sleep(10); return r
def submit():
    js("""(function(){const b=[...document.querySelectorAll('button')].find(x=>x.innerText.trim()==='Submit'); b.click();})()"""); time.sleep(4)
    js("""(function(){const bs=[...document.querySelectorAll('button')].filter(x=>x.innerText.trim()==='Submit'); bs[bs.length-1].click();})()"""); time.sleep(12)
def remaining():
    return re.findall(r"\d+ OF \d+ QUESTIONS REMAINING", js("document.body.innerText"))
def groups():
    return json.loads(js("""JSON.stringify((function(){const m={};const order=[];document.querySelectorAll('input[type=radio]').forEach((r,i)=>{if(!m[r.name]){m[r.name]=[];order.push(r.name);} m[r.name].push(i);}); return order.map(n=>m[n]);})())"""))
def answer_radios(ANS):
    g=groups(); assert len(g)==len(ANS),(len(g),len(ANS))
    for a,gr in zip(ANS,g):
        idx={'T':0,'F':1}[a] if (a in 'TF') else "ABCD".index(a)
        js("document.querySelectorAll('input[type=radio]')[%d].click()"%gr[idx]); time.sleep(0.25)
def combo_options(i):
    js("document.querySelectorAll('[role=combobox]')[%d].scrollIntoView({block:'center'})"%i); time.sleep(0.6)
    r=json.loads(js("JSON.stringify((function(){const b=document.querySelectorAll('[role=combobox]')[%d].getBoundingClientRect(); return [b.x+b.width/2,b.y+b.height/2];})())"%i))
    click(*r); time.sleep(0.9)
    o=js("JSON.stringify([...document.querySelectorAll('[role=option]')].filter(e=>e.getBoundingClientRect().height>0).map(e=>e.innerText.trim()))")
    cmd("Input.dispatchKeyEvent",type="keyDown",key="Escape"); cmd("Input.dispatchKeyEvent",type="keyUp",key="Escape"); time.sleep(0.4)
    return json.loads(o)
def pick_combo(i,w):
    js("document.querySelectorAll('[role=combobox]')[%d].scrollIntoView({block:'center'})"%i); time.sleep(0.6)
    r=json.loads(js("JSON.stringify((function(){const b=document.querySelectorAll('[role=combobox]')[%d].getBoundingClientRect(); return [b.x+b.width/2,b.y+b.height/2];})())"%i))
    click(*r); time.sleep(0.9)
    o=json.loads(js("JSON.stringify((function(){const o=[...document.querySelectorAll('[role=option]')].filter(e=>e.innerText.trim()===%s&&e.getBoundingClientRect().height>0); const b=o[o.length-1].getBoundingClientRect(); return [b.x+b.width/2,b.y+b.height/2];})())"%json.dumps(w)))
    click(*o); time.sleep(0.9)
def mark_started(prefix,n):
    st=statuses(); k=[i for i,x in enumerate(st) if x.startswith("Status for "+prefix)][0]
    for idx in range(k,k+n):
        if statuses()[idx].endswith("Started"):
            js("""(function(){const b=document.querySelectorAll('button[aria-label^="Status for"]')[%d]; b.scrollIntoView({block:'center'}); b.click();})()"""%idx); time.sleep(2.5)
    return statuses()[k:k+n+1]
def evalq():
    """27-item rating questionnaire: positive pole on every item, '2' on the last."""
    POS_LEFT={3,4,5,9,12,17,18,19,21,23,24,25}
    js("""(function(){const b=[...document.querySelectorAll('button,a')].find(x=>x.innerText.trim()==='First'); if(b) b.click();})()"""); time.sleep(1.5)
    bad=[]
    for q in range(1,28):
        idx=1 if q==27 else (0 if q in POS_LEFT else 6)
        r=js("(function(){const r=[...document.querySelectorAll('input[type=radio]')]; const t=r[%d]; if(!t) return 'noradio'; t.click(); return r.filter(x=>x.checked).length+'/'+r.length;})()"%idx)
        if r not in('1/7','1/2'): bad.append((q,r))
        time.sleep(0.8)
        if q<27:
            js("""(function(){const b=[...document.querySelectorAll('button,a')].find(x=>x.innerText.trim()==='Next'); if(b) b.click();})()"""); time.sleep(1.2)
    return bad
def grade_of(name):
    cmd("Page.navigate", url=f"https://bb.uhasselt.be/ultra/courses/{CID}/grades"); time.sleep(12)
    t=js("document.body.innerText") or ""; k=t.find(name)
    return t[k:k+110].replace("\n"," | ") if k>=0 else "nf"
def vid(name,fid):
    ck=cmd("Network.getCookies",urls=["https://bb.uhasselt.be/"])["cookies"]
    hdr="; ".join(f"{c['name']}={c['value']}" for c in ck)
    cmd("Page.navigate", url=f"https://bb.uhasselt.be/ultra/courses/{CID}/file/{fid}?courseId={CID}"); time.sleep(9)
    src=js("(document.querySelector('video')||{}).src||''")
    if not src: return None
    d=os.path.expanduser("~/Desktop/StudyBot/study/bbtools/media"); os.makedirs(d,exist_ok=True)
    subprocess.run(["curl","-sL","-H","Cookie: "+hdr,"-o",f"{d}/{name}.mp4",src])
    subprocess.run(["ffmpeg","-nostdin","-y","-loglevel","error","-i",f"{d}/{name}.mp4","-vn","-ac","1","-ar","16000",f"{d}/{name}.wav"])
    subprocess.run([os.path.expanduser("~/Desktop/StudyBot/.venv/bin/whisper"),f"{d}/{name}.wav","--model","small","--language","en","--output_format","txt","--output_dir",d],capture_output=True)
    return open(f"{d}/{name}.txt").read()
