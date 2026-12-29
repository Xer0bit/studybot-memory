#!/bin/bash
# Builds studybot.exe for Windows from Linux and packs dist/StudyBot-Windows.zip.
# Zig is the C cross-compiler (installed with pip into target/zig-tools, no root needed).
set -euo pipefail
cd "$(dirname "$0")/.."
T="$PWD/target/zig-tools"
mkdir -p "$T"
[ -d "$T/zigpy/ziglang" ] || python3 -m pip install --quiet --target "$T/zigpy" ziglang
cat > "$T/zigcc.sh" <<WEOF
#!/bin/bash
# Zig brings its own mingw runtime: drop the gcc/mingw libraries rustc asks for, and the conflicting --target flag.
args=()
for a in "\$@"; do case "\$a" in --target=*|-lgcc_eh|-l:libpthread.a|-lmsvcrt|-lmingwex|-lmingw32|-lgcc) ;; *) args+=("\$a");; esac; done
exec env PYTHONPATH=$T/zigpy python3 -m ziglang cc -target x86_64-windows-gnu "\${args[@]}" -lunwind
WEOF
printf '#!/bin/sh\nexec env PYTHONPATH=%s/zigpy python3 -m ziglang ar "$@"\n' "$T" > "$T/zigar.sh"
printf '#!/bin/sh\nexec env PYTHONPATH=%s/zigpy python3 -m ziglang dlltool "$@"\n' "$T" > "$T/x86_64-w64-mingw32-dlltool"
chmod +x "$T/zigcc.sh" "$T/zigar.sh" "$T/x86_64-w64-mingw32-dlltool"
rustup target add x86_64-pc-windows-gnu
export PATH="$T:$PATH" CC_x86_64_pc_windows_gnu="$T/zigcc.sh" AR_x86_64_pc_windows_gnu="$T/zigar.sh" CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$T/zigcc.sh"
cargo build --release --target x86_64-pc-windows-gnu

OUT=dist/StudyBot-Windows
mkdir -p "$OUT/prompts"
cp -f target/x86_64-pc-windows-gnu/release/studybot.exe "$OUT/studybot.exe"
cp -f prompts/*.md "$OUT/prompts/"
cp -f windows/setup-windows.ps1 windows/README-Windows.txt "$OUT/"
cp -f windows/env.example "$OUT/.env.example"
python3 - <<'PEOF'
import os, zipfile
src = "dist/StudyBot-Windows"
with zipfile.ZipFile("dist/StudyBot-Windows.zip", "w", zipfile.ZIP_DEFLATED) as z:
    for root, _, files in os.walk(src):
        for f in files:
            p = os.path.join(root, f)
            z.write(p, os.path.relpath(p, "dist"))
PEOF
echo "Built: dist/StudyBot-Windows.zip"
