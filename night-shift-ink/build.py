import base64,os,subprocess,sys,shutil
from pathlib import Path
here=Path(__file__).resolve().parent
os.chdir(here)
out=Path(os.environ.get("DIST",here/"dist")).resolve()
out.mkdir(exist_ok=True,parents=True)
tmp=here/"build"
tmp.mkdir(exist_ok=True)
resource=Path(os.environ.get("VIOLET_AGENT_APP","/Applications/Violet Agent.app"))/"Contents/Resources"
tc=resource/"toolchain"
tools=resource/"violet-runtime/tools"
bin=tc/"bin"
def run(*a):
    subprocess.run(list(map(str,a)),check=True)
flags=["-O3","-ffast-math","-fno-math-errno","-fno-strict-aliasing","-fwrapv"]
if "web" in sys.argv or len(sys.argv)==1:
    cc=bin/"clang" if bin.exists() else "clang"
    run(cc,"-target","wasm32","-ffreestanding","-fno-builtin",*flags,"-c","engine.c","-o",tmp/"night.o")
    ld=[bin/"lld","-flavor","wasm"] if bin.exists() else ["wasm-ld"]
    run(*ld,"--no-entry","--strip-all","--export-memory",*["--export="+a for a in "boot restore advance pixels contact size density pauseGame togglePause toggleSound status audio".split()],tmp/"night.o","-o",tmp/"game.wasm")
    (out/"Night Shift Ink.html").write_text(Path("shell.html").read_text().replace("__WASM__",base64.b64encode((tmp/"game.wasm").read_bytes()).decode()).replace("__LICENSE__",Path("CREDITS.txt").read_text()))

if "phone" in sys.argv or len(sys.argv)==1:
    sys.path.insert(0,str(tools))
    import elf_check
    target='aarch64-unknown-linux-musl'
    sysroot=tc/'sysroot'/target
    lib=sysroot/'lib'
    seal=tmp/'seal.o'
    run(bin/'rustc','--edition=2021','--crate-type=lib','--emit=obj','-C','opt-level=2','-C','panic=abort','-C','relocation-model=pic','-C','codegen-units=1','--target',target,'--sysroot',tc,tools/'relro_seal.rs','-o',seal)
    builtins=next(tc.glob('lib/clang/*/lib/linux/libclang_rt.builtins-aarch64.a'))
    stage=tmp/'package'
    (stage/'bin').mkdir(parents=True,exist_ok=True)
    app=stage/'bin/sunfall'
    run(bin/'clang','--target=aarch64-linux-musl','--sysroot='+str(sysroot),'-isystem',sysroot/'include','-mcpu=cortex-a53','-mno-outline-atomics','-fPIE','-static-pie','-nostdlib','-Wl,-z,text,-z,relro,-z,max-page-size=65536,-s','-fuse-ld=lld','-B'+str(bin),*flags,lib/'rcrt1.o',lib/'crti.o',seal,'phone.c','-L'+str(lib),'-lc',builtins,lib/'crtn.o','-o',app)
    info=elf_check.inspect(app.read_bytes(),'aarch64')
    errors=elf_check.problems(info)
    assert not errors,errors
    manifest=tmp/'manifest.txt'
    manifest.write_text('caps: audio-out\n')
    body=manifest.read_bytes()
    (out/'sunfall.violet').write_bytes(app.read_bytes()+body+len(body).to_bytes(2,'little')+b'VMF1')
    shutil.copy('CREDITS.txt',stage/'CREDITS.txt')
    run(sys.executable,tools/'vbundle.py','--dir',stage,'--entry','bin/sunfall','--manifest',manifest,'-o',out/'Night Shift Ink.vbdl')
    run(sys.executable,tools/'vbundle.py','--inspect',out/'Night Shift Ink.vbdl')
