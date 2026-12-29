StudyBot for Windows
====================

First time (about 10 minutes, mostly downloads)
  1. Unzip this folder somewhere you keep, for example Documents\StudyBot. Keep all files together.
  2. Right-click setup-windows.ps1 and choose "Run with PowerShell".
     It downloads yt-dlp, ffmpeg, pdftotext and Whisper (speech to text) into this folder.
     If Windows asks to install Python, let it, then run setup-windows.ps1 once more.
  3. Open the file ".env" in Notepad and fill in your keys (DEEPSEEK_API_KEY, JEV_API_KEY, OPEN_ROUTER_API).
     Optional: DISCORD_WEBHOOK to get your notes and progress in a Discord channel.

Every time
  1. Double-click studybot.exe.
  2. It asks which browser to use: 1 = Chrome, 2 = Edge, 3 = Firefox. Press Enter for the default.
  3. The browser opens on the university portal. Log in as you normally do (including any code on your phone).
  4. As soon as you are in, StudyBot takes over in that same window. Do not close the window while it works.
     The login is remembered in StudyBot's own browser profile, so the next runs do not ask again.
  5. Lectures play in the browser (you can listen). Notes are saved in the "knowledge" folder.

If something looks stuck
  - Open a terminal (Windows Terminal or PowerShell) in this folder and run:
        .\studybot.exe progress     what is covered, per course
        .\studybot.exe sync         read the portal's progress marks and the lecture list into the database
        .\studybot.exe stop         close the automated browser if it was left open
  - Windows SmartScreen may warn about an unsigned program: choose "More info", then "Run anyway".
  - Antivirus programs sometimes slow the first start, while the browser driver is downloaded.
  - Your own browser windows are never touched. StudyBot uses its own profile folder (browser-profile).

Privacy
  - .env holds your keys. Do not share it. This package does not contain anyone's keys.
