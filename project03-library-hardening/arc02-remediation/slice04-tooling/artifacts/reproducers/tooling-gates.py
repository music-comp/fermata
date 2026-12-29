import os, subprocess, tempfile, pathlib, shutil
with tempfile.TemporaryDirectory() as work:
 root=pathlib.Path(work)
 shutil.copyfile("Makefile",root/"Makefile")
 callfile=root/"calls"
 for name in ["git","cargo","cargo-binstall","cargo-outdated","rustc"]:
  f=root/name
  f.write_text("""#!/bin/sh
case "$1" in
  publish|push|outdated|llvm-cov)
    printf '%s\\n' "$*" >> "$LOG"
    printf '%s\\n' "$REPORT"
    exit "$RC" ;;
esac
exit 0
""")
  f.chmod(0o755)
 (root/'crates/fermata').mkdir(parents=True)
 count=0
 for shell in ['dash','bash']:
  def run(target,reply='',rc=0,report='',ok=False,expected=''):
   global count
   callfile.write_text('')
   p=subprocess.run(['make','SHELL=/bin/'+shell,*target.split()],text=True,capture_output=True,cwd=root,env=dict(os.environ, PATH=work+':/usr/bin:/bin',LOG=str(callfile),REPORT=report,RC=str(rc)),input=reply)
   calls=callfile.read_text().strip()
   assert (p.returncode==0)==ok and calls==expected,(shell,target,p.returncode,calls,p.stdout,p.stderr)
   count+=1
  for x in ['', 'n\n','\n','Yup\n']:
   run('publish',x)
  run('publish-one CRATE=fermata','n\n')
  run('publish-one CRATE=other','yes\n')
  run('publish','yes\n',ok=True,expected='publish --locked -p fermata')
  run('publish','y\n',rc=42,expected='publish --locked -p fermata')
  run('publish-dry-run',ok=True,expected='publish --dry-run --locked -p fermata')
  run('push GIT_REMOTES=mock',rc=42,expected='push mock refs/heads/main:refs/heads/main')
  run('check-deps',rc=42,expected='outdated --root-deps-only --ignore-external-rel')
  run('check-deps',report='test  1.0.0   ---   2.0.0',ok=True,expected='outdated --root-deps-only --ignore-external-rel')
  run('check-deps',report='test  1.0.0  1.1.0  2.0.0',expected='outdated --root-deps-only --ignore-external-rel')
  run('coverage',rc=1,expected='llvm-cov --lib --no-default-features --fail-under-lines 95')
  (root/"cargo-binstall").rename(root/"hidden")
  for tool,body in [("curl", 'echo partial; exit "$RC"'), ("bash", 'echo ran >> "$LOG"; exit 0')]:
   path=root/tool
   path.write_text("#!/bin/sh\n"+body+"\n")
   path.chmod(0o755)
  run("ensure-binstall",rc=42)
  run("ensure-binstall",ok=True,expected="ran")
  (root/"hidden").rename(root/"cargo-binstall")
 print(f"{count} inert release and build control cases passed")
