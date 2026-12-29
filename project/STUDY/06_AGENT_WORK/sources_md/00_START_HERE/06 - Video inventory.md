# Video inventory — what we hold, and what is only on Blackboard

Checked on disk 28 October 2026.

## Videos we actually have (files)

| Course | File | Length | Transcript |
|---|---|---|---|
| 01 Behavioural Interventions | `materials/Online module …/2111-Introduction.mp4` | 2 min 34 s | yes |
| 02 Intelligent Solutions | `materials/Course content/Introduction-to-the-course-2026---2027.mp4` | 4 min 57 s | yes |
| 02 Intelligent Solutions | `materials/Course content/Lecture 1 & 2 Videos/Archive.zip` → `Les1_Introduction_to_IST.mp4` | ~35 min | yes |
| 02 Intelligent Solutions | same archive → `Les2_APTS.mp4` | ~30 min | yes |
| 04 Transport Infrastructure | `materials/Course content/Introduction to the course/Introduction-26-27.mp4` | 5 min 35 s | yes |
| 05 Transport Modelling | `materials/Course Introductory Video/Introduction-video-4327-Transport-Modelling (2).mp4` | 5 min 14 s | yes |

Six recordings, all transcribed. The IST lecture 1 and 2 files live inside the ZIP — extract it to
watch them (`unzip "materials/Course content/Lecture 1 & 2 Videos/Archive.zip"`).

## Videos that exist only inside Kaltura (not on disk)

| Course | Where | Portal content id |
|---|---|---|
| 01 Behavioural Interventions | "Lecture recordings - Kaltura Media Gallery" | `_686099_1` |
| 03 Sustainable Transportation Policy | "Lecture recordings & self-study videos - Kaltura Media Gallery" | `_706879_1` |
| 05 Transport Modelling | "Kaltura Media Gallery" | `_696324_1` |
| 04 Transport Infrastructure | Lectures 6 and 7 ("Road safety analysis", "Speed management") — two embedded players each | items under `_21354_1` |

These are LTI players, so there is no file to fetch. Two ways to get the content:

**Fast route (recommended).** Open the gallery once in the automation browser, read the entry id from
the player, then download the audio and transcribe locally — the pipeline already used for the six
files above runs at about eight times real time, so a 45-minute lecture becomes a readable transcript
in roughly six minutes.

**Manual route.** Play the video and take notes; slower, and you cannot search it afterwards.

## How the transcripts were made

    ffmpeg -i <video> -vn -ac 1 -ar 16000 audio.wav
    whisper audio.wav --model small --language en --output_format txt --output_dir transcripts/

Model on disk: `~/.cache/whisper/small.pt` (483 MB). No network needed.

## Coverage in plain numbers

| Course | Lectures that exist | Recordings transcribed | Remaining |
|---|---|---|---|
| Behavioural Interventions | step recordings + online module (8 submodules) | module intro only | step recordings (Kaltura) |
| Intelligent Solutions | 5 lectures + 4 work sessions | lectures 1 and 2 | lectures 3–5, work sessions 3–4 |
| Sustainable Transport Policy | 3 lectures + 4 self-study videos | none as video (all four were already transcribed from audio) | Kaltura gallery |
| Transport Infrastructure | 7 lectures | intro only | lectures 1–7 players |
| Transport Modelling | 4 lectures + 3 work sessions | intro only | lectures 1–4 (Kaltura) |
