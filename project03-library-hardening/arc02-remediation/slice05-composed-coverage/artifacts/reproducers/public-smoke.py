"""Run from source or the unpacked crate. Pass the built Fermata binary."""
import json
from pathlib import Path
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

exe = Path(sys.argv[1]).resolve()
readme = Path("README.md").read_text()
source = re.search(r'\x60{3}lisp\n(.*?)\x60{3}',readme,re.S)[1]
def call(*args, text="", ok=True):
    p = subprocess.run([exe,"--no-color",*args],capture_output=True,text=True,input=text)
    assert (p.returncode==0 if ok else p.returncode==1), (args,p.stderr)
    if not ok:
        assert not p.stdout and p.stderr and "panicked" not in p.stderr, (p.stdout,p.stderr)
    return p.stdout
print(call("--version").strip())
for topic in "targets syntax durations pitches clefs keys dynamics articulations ornaments instruments barlines accidentals noteheads fermatas".split():
    sections = json.loads(call("show", topic, "--format", "json"))
    assert sections and all(isinstance(section["name"], str) and section["items"] and all("keyword" in i and "description" in i for i in section["items"]) for section in sections),topic
print("14 show JSON topic controls passed")
call("check", text=source)
xml = call("compile", text=source)
score = ET.fromstring(xml)
assert len(score.findall("part/measure")) == 2
assert "".join(n.text for n in score.findall(".//pitch/step")) == "CDEFGABC"
assert [int(n.text) for n in score.findall(".//duration")] == [960]*8
assert score.findtext("work/work-title") == "C Major Scale"
assert score.findtext("identification/creator") == "Anonymous"
editable = call("import",text=xml)
call("check",text=editable)
assert call("compile",text=editable) == xml
struct = call("import","--format","structural",text=xml)
assert ":content" in struct and "part-list" in struct and "C Major Scale" in struct
print("README scale, XML structure, editable round trip and structural inspection passed")
p = '(score (part :piano (measure (tuplet 3:2 (note c4 :8) (note d4 :8) (note e4 :8)))))'
t = call("compile",text=p)
assert [int(n.text) for n in ET.fromstring(t).findall(".//duration")] == [320]*3
assert call("compile",text=call("import",text=t))==t
for bad in ['(note é4 :q)','(note d4 :bad)','(note g4 :q :staff 65536)','(tuplet 0:2 (note d4 :8))']:
    for sub in ['compile','check']:
        call(sub,text=f'(score (part :piano (measure {bad})))',ok=False)
for bad in [xml+"<extra/>",xml.replace("<duration>960</duration>",""),xml.replace("<duration>960","<duration>959"),xml.replace("</measure>","<harmony/></measure>")]:
    call("import",text=bad,ok=False)
print("Triplet timing, eight invalid language checks and four invalid/lossy XML cases passed")
