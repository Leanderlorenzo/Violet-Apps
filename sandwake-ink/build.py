"""Package the same C game for VioletOS and for offline web browsers."""
from pathlib import Path
import subprocess, os, sys, base64
root = Path(__file__).resolve().parent
os.chdir(root)
out = Path(os.environ.get('DIST', root/'dist')).resolve()
out.mkdir(exist_ok=True, parents=True)
build = root/'build'
build.mkdir(exist_ok=True)
resources=Path(os.environ.get('VIOLET_AGENT_APP','/Applications/Violet Agent.app'))/'Contents/Resources'
tc=resources/'toolchain'
tools=resources/'violet-runtime/tools'
bin=tc/'bin'
def call(*args):
    subprocess.run(list(map(str,args)), check=True)
flags=['-O3','-ffast-math','-fno-math-errno','-fwrapv','-fno-strict-aliasing']
if len(sys.argv)==1 or 'web' in sys.argv:
    obj=build/'sand.o'
    code=build/'sand.wasm'
    call(bin/'clang' if bin.exists() else 'clang','-target','wasm32','-ffreestanding','-fno-builtin',*flags,'-c','engine.c','-o',obj)
    ld=[bin/'lld','-flavor','wasm'] if bin.exists() else ['wasm-ld']
    exports='boot size insets pixels advance audio key move contact pauseGame status touchMode'
    call(*ld,'--no-entry','--export-memory','--strip-all',*['--export='+e for e in exports.split()],obj,'-o',code)
    (out/'Sandwake.html').write_text(Path('shell.html').read_text().replace('__WASM__',base64.b64encode(code.read_bytes()).decode()))
if len(sys.argv)==1 or 'phone' in sys.argv:
    sys.path.insert(0,str(tools))
    import elf_check
    arch='aarch64-unknown-linux-musl'
    sysroot=tc/'sysroot'/arch
    lib=sysroot/'lib'
    seal=build/'seal.o'
    call(bin/'rustc','--edition=2021','--crate-type=lib','--emit=obj','-C','opt-level=2','-C','panic=abort','-C','relocation-model=pic','-C','codegen-units=1','--target',arch,'--sysroot',tc,tools/'relro_seal.rs','-o',seal)
    runtime=next(tc.glob('lib/clang/*/lib/linux/libclang_rt.builtins-aarch64.a'))
    stage=build/'ink-package'
    (stage/'bin').mkdir(exist_ok=True,parents=True)
    app=stage/'bin/sandwakeink'
    call(bin/'clang','--target=aarch64-linux-musl','--sysroot='+str(sysroot),'-isystem',sysroot/'include','-mcpu=cortex-a53','-mno-outline-atomics','-fPIE','-static-pie','-nostdlib','-Wl,-z,text,-z,relro,-z,max-page-size=65536,-s','-fuse-ld=lld','-B'+str(bin),*flags,lib/'rcrt1.o',lib/'crti.o',seal,'phone.c','-L'+str(lib),'-lc',runtime,lib/'crtn.o','-o',app)
    defects=elf_check.problems(elf_check.inspect(app.read_bytes(),'aarch64'))
    assert not defects,defects
    manifest=build/'manifest.txt'
    body=b'caps: audio-out\n'
    manifest.write_bytes(body)
    (out/'sandwakeink.violet').write_bytes(app.read_bytes()+body+len(body).to_bytes(2,'little')+b'VMF1')
    call(sys.executable,tools/'vbundle.py','--dir',stage,'--entry','bin/sandwakeink','--manifest',manifest,'-o',out/'Sandwake.vbdl')
    call(sys.executable,tools/'vbundle.py','--inspect',out/'Sandwake.vbdl')
