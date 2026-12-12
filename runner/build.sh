#!/bin/sh
set -e
cd "$(dirname "$0")"
for l in kernel32 user32 advapi32; do llvm-dlltool -m i386:x86-64 -d $l.def -l $l.lib; done
clang --target=x86_64-pc-windows-msvc -O1 -ffreestanding -fno-builtin -fno-stack-protector -mno-stack-arg-probe \
  -Wall -Wno-incompatible-pointer-types -Wno-pointer-sign -c vodka_ko.c -o vodka_ko.obj
lld-link /nologo /entry:entry /subsystem:windows /nodefaultlib /out:vodka_ko.exe vodka_ko.obj kernel32.lib user32.lib advapi32.lib
