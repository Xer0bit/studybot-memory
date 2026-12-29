# Lecture audio → transcript (the fast path into a video)

Watching is the slowest way to absorb a lecture. Transcribe first, then read
and write notes from the transcript; the transcript is also searchable later.

## Command

```bash
# whisper lives in the project venv, not on PATH
WHISPER=~/Desktop/StudyBot/.venv/bin/whisper
MODEL=~/.cache/whisper/small.pt            # 'small' already downloaded

ffmpeg -y -loglevel error -i "<video>" -vn -ac 1 -ar 16000 /tmp/lec.wav
$WHISPER /tmp/lec.wav --model small --output_format txt \
         --output_dir ~/Desktop/StudyBot/transcripts --language en
rm -f /tmp/lec.wav                          # ~1.9 MB per minute at 16 kHz mono
```

Batch several files in one background command with `notify_on_complete=true`:
extract → transcribe → `rm` the wav → echo `done <stem> <word count>`, so the
notification itself proves which files finished.

**Write the wav inside the project tree, never into `~/.hermes/cache/scratch` or `/tmp`, for a batch
that runs for hours.** The scratch directory is cleared when idle, so the pruner deletes the working
wav mid-file and whisper exits without an error line — the job looks alive, produces nothing, and
leaves one large orphan wav behind as the only clue. Point the temp path at
`STUDY/06_AGENT_WORK/wav` and delete per-file after each transcription. A single short file through
`/tmp` is fine; a 20-hour, 13-file queue is not.

**Quote every path, and never interpolate a stem unquoted.** Course media names
carry spaces, parentheses and double spaces (`Introduction-video-4327-Transport-Modelling (2).mp4`,
`Transport_Modelling__4_Distribution_part_2 .pptx`), and whisper writes the
transcript under exactly that stem. An unquoted `wc -w < transcripts/$stem.txt`
dies with `ambiguous redirect` and the batch echoes an empty word count — which
reads like the file was never produced when it is on disk. End the batch with
`ls -l transcripts/` and check byte sizes before reporting which lectures are
transcribed.

**Transcripts from different courses collide — prefix the stem with the course number.** The landing
directory is flat (`~/Desktop/StudyBot/transcripts/`) while several courses name their recordings
identically: Sustainable Transportation Policy and Transport Modelling both have `Lecture 1`,
`Lecture 2`, `Lecture 3` and `Work Session 1`, so `<stem>.txt` silently overwrites the earlier
course's output and the word-count echo still looks healthy. Write
`transcripts/<NN> - <stem>.txt` using the course folder's own number (`03 - Lecture 1.txt`), and keep
the per-course copy in `STUDY/<NN>_<Course>/text/<stem>.mp4.txt` for the note pipeline to cite.

## Measured throughput (12-core CPU, model `small`)

| audio | wall time |
|---|---|
| 5 min | ~37 s |
| 45 min | ~6 min |
| 2 h | ~15 min |

That is roughly 8x realtime. Do not ask the user to sit through a video when a
5-minute slice would have told you the content.

## Source types

- **mp4/mkv already downloaded** (e.g. course intro videos, archive of lecture
  recordings): straight through the command above.
- **`.wav` already in `knowledge/courses/<slug>/audio/`**: skip ffmpeg, feed the
  wav directly.
- **Kaltura LTI galleries** (`resource/x-bb-blti-link`): the API gives no file and no entry id, but
  the media **is** downloadable — partner `2764431`, no auth, no cookies:
  `https://cdnapisec.kaltura.com/p/2764431/sp/276443100/playManifest/entryId/<entryId>/format/download`.
  Getting the entry ids needs a native click on the gallery row and a read inside iframe 0; the full
  recipe is under "Fetching real files" in SKILL.md. Treat a Kaltura gallery as a normal video source
  downstream of that download, and do **not** report it as an unsolved gap. Verify each file's duration
  with `ffprobe` against the timestamp the gallery shows before transcribing — the link order is not the
  title order, and a truncated download still returns HTTP 200.

## Quality check before using a transcript

Read the first ~600 characters. If it opens mid-sentence, contains loops of
the same phrase, or invents proper nouns, the model mis-heard the audio: try
`--model medium` or flag the transcript as unreliable. Names of lecturers and
acronyms are the usual casualties; never quote a number from a transcript that
has not been cross-checked against a slide or handbook.

## Transcribing an inbound voice note (the gateway says it could not)

An audio attachment can arrive as `[voice message could not be transcribed
automatically]` with just a path to an `.ogg`. It is short, so transcribe it
locally instead of asking the user to retype it — but use the lean CPU route,
not `uv tool run --from openai-whisper`: that resolves the full CUDA torch
stack (gigabytes of `nvidia-*` wheels) before it can start, which is how a
3-second clip turns into a stalled download.

```bash
python3 -m venv /tmp/fw && /tmp/fw/bin/pip install -q --no-cache-dir faster-whisper
ffmpeg -y -loglevel error -i <inbound.ogg> -ar 16000 -ac 1 /tmp/vm.wav
```

Decode the wav with the standard library and hand `transcribe()` the array:
passing a path routes through `faster_whisper.audio.decode_audio`, which opens
it with `av` and breaks when the installed `av` does not match the version the
package was built against (`TypeError: open() got an unexpected keyword argument
'metadata_errors'`). The array path needs no `av` at all:

```python
import wave, numpy as np
from faster_whisper import WhisperModel

w = wave.open("/tmp/vm.wav", "rb")
raw = w.readframes(w.getnframes()); rate, ch = w.getframerate(), w.getnchannels(); w.close()
a = np.frombuffer(raw, np.int16).astype(np.float32) / 32768.0
if ch > 1:
    a = a.reshape(-1, ch).mean(axis=1)

m = WhisperModel("small", device="cpu", compute_type="int8")
segs, info = m.transcribe(a, language="ur", beam_size=5, vad_filter=True)
print(info.language, info.language_probability)
print(" ".join(s.text.strip() for s in segs))
```

- Set `language` to the language of the thread (`ur`, `hi`) rather than letting
  detection guess; Urdu returned `ur` at 1.0 on a two-second clip.
- The transcript is often colloquial and partly garbled ("اس کو وٹس اپ ڈینہ" for
  "واتس اپ پر دے دینا"). Read the intent, then state what you took it to mean and
  what you did, so a mishearing is correctable in one line instead of silently
  driving the wrong action.
- Run it in the background with `notify_on_complete=true`; first run downloads the
  model (~800 MB for `small`) and takes minutes even though the clip is seconds.

## Downstream

Transcripts land in `~/Desktop/StudyBot/transcripts/<stem>.txt`. Notes written
from them must cite the transcript path in their `Source:` line, and the
bundle handed to the contact zips `transcripts/` together with the notes and
the assignment briefs.
