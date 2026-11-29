"""Cross-version state check: a project saved by the old version and one saved by the new version
with the same values, both opened in the new version, must show the same parameter values.
usage: xversion.py <qa-dir with a running bridge> <fx name> <old.rpp> <new.rpp>"""
import sys, os, shutil
sys.path.insert(0, os.environ["REAPER_QA_SCRIPTS"])  # the folder that holds reaper_qa.py
import reaper_qa as rq

qa, fx, old, new = sys.argv[1:5]
b = rq.Bridge(qa)
b.call("add_fx", name=fx)  # the bridge reopens projects on the track and slot of the plug-in it added


def load(src, name):
    dst = os.path.join(os.path.abspath(qa), name)  # a copy: REAPER must not touch the evidence file
    shutil.copyfile(src, dst)
    b.call("open_project", path=dst)
    return {p["index"]: p for p in b.call("params")["params"]}


a, c = load(old, "old.rpp"), load(new, "new.rpp")
assert a and len(a) == len(c), (len(a), len(c))
bad = [(a[i]["name"], a[i]["text"], c[i]["text"]) for i in sorted(a) if not rq.same_value(a[i], c[i])]
distinct = len({round(p["value"], 3) for p in a.values()})
print("%d parameters, %d distinct values, %d differ" % (len(a), distinct, len(bad)))
for row in bad:
    print("  DIFF %s: old project %s, new project %s" % row)
print("PASS" if not bad and distinct > 10 else "FAIL")
