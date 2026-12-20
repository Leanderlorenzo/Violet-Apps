#!/usr/bin/env python3
"""Build the experimental CPU port with a Violet shipped toolchain."""
import argparse,subprocess
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--toolchain',type=Path,required=True);p.add_argument('--seal-source',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args()
root=Path(__file__).resolve().parent;tc=a.toolchain.resolve();out=a.output.resolve();out.mkdir(parents=True,exist_ok=True);lib=tc/'sysroot/aarch64-unknown-linux-musl/lib'
def run(args):subprocess.run([str(x) for x in args],cwd=root,check=True)
run([tc/'bin/rustc','--edition=2021','--crate-type=lib','--emit=obj','-C','opt-level=2','-C','panic=abort','-C','relocation-model=pic','--target','aarch64-unknown-linux-musl','--sysroot',tc,a.seal_source.resolve(),'-o',out/'seal.o'])
flags=['--target=aarch64-linux-musl','--sysroot='+str(lib.parent),'-isystem',str(lib.parent/'include'),'-fPIE','-O3','-ffp-contract=fast','-fno-math-errno','-D_GNU_SOURCE','-DCONFIG_VERSION="2026-06-04"','-ffreestanding','-Ivendor/compat','-Ivendor/quickjs','-Ivendor/zlib','-ffile-prefix-map='+str(root)+'=/app']
sources=['phone.c']+['vendor/quickjs/'+n+'.c' for n in ['quickjs','dtoa','libregexp','libunicode','cutils']]+['vendor/zlib/'+n+'.c' for n in ['adler32','crc32','inffast','inflate','inftrees','uncompr','zutil']]
objects=[]
for i,source in enumerate(sources):
 obj=out/(str(i)+'.o');run([tc/'bin/clang',*flags,'-c',source,'-o',obj]);objects.append(obj)
builtins=next(tc.glob('lib/clang/*/lib/linux/libclang_rt.builtins-aarch64.a'))
run([tc/'bin/clang','--target=aarch64-linux-musl','--sysroot='+str(lib.parent),'-fuse-ld=lld','-nostdlib','-static-pie','-Wl,-z,text,-z,relro,-z,max-page-size=65536,-s',lib/'rcrt1.o',lib/'crti.o',out/'seal.o',*objects,'-L'+str(lib),'-lm','-lc',builtins,lib/'crtn.o','-o',out/'mulholland.elf'])
print(out/'mulholland.elf')
