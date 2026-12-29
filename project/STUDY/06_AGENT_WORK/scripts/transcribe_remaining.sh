#!/usr/bin/env bash
# Transcribe remaining Kaltura lectures (STP + Transport Modelling) to txt and PDF.
set -u
ROOT="$HOME/Desktop/StudyBot"
WS="$ROOT/.venv/bin/whisper"
PDF="$ROOT/STUDY/06_AGENT_WORK/scripts/txt_to_pdf.py"
WAV="$ROOT/STUDY/06_AGENT_WORK/wav"
mkdir -p "$WAV"

run_course () {
  local dir="$1"        # course dir name under STUDY
  local slug="$2"       # course label for the cover
  local src="$ROOT/STUDY/$dir/materials/Kaltura lectures"
  local out="$ROOT/STUDY/$dir/lecture transcripts"
  local txt="$ROOT/transcripts"
  local text="$ROOT/STUDY/$dir/text"
  mkdir -p "$out" "$txt" "$text"

  for mp4 in "$src"/*.mp4; do
    [ -e "$mp4" ] || continue
    local name; name="$(basename "$mp4" .mp4)"
    local t="$txt/${dir:0:2} - ${name}.txt"
    local p="$out/${name}.pdf"

    if [ -s "$p" ]; then echo "SKIP $name (pdf exists)"; continue; fi

    echo "=== $name : audio"
    ffmpeg -nostdin -y -loglevel error -i "$mp4" -vn -ac 1 -ar 16000 "$WAV/t.wav" || { echo "  ffmpeg FAIL"; continue; }

    echo "=== $name : whisper"
    "$WS" "$WAV/t.wav" --model small --language en --output_format txt \
          --output_dir "$WAV" >/dev/null 2>&1

    if [ -s "$WAV/t.txt" ]; then
      mv "$WAV/t.txt" "$t"
      cp "$t" "$text/${name}.mp4.txt"
      /usr/bin/python3 "$PDF" "$t" "$p" "$name" "Recorded lecture and/or work session" "$slug" \
        >/dev/null 2>&1
      echo "  -> $(wc -w < "$t") words, $(pdfinfo "$p" 2>/dev/null | awk '/^Pages/{print $2}')p"
    else
      echo "  whisper produced nothing"
    fi
    rm -f "$WAV/t.wav"
  done
}

run_course "03_Sustainable_Transportation_Policy_DL" "Sustainable Transportation Policy_DL (4328), 2026-2027"
run_course "05_Transport_Modelling_DL" "Transport Modelling_DL (4327), 2026-2027"

echo "=== ALL COURSES TRANSCRIBED ==="
ls -1 "$ROOT"/STUDY/*/"lecture transcripts"/*.pdf 2>/dev/null | wc -l
df -h "$HOME" | tail -1
