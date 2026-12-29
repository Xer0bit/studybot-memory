---
name: studybot-memory
description: Restore StudyBot project memory and Blackboard tooling.
version: 0.1.0
author: Muhammad Sameer (Xer0bit), Hermes Agent
license: MIT
platforms: [linux, macos]
metadata:
  hermes:
    tags: [studybot, blackboard, memory]
    related_skills: [studybot-blackboard-automation]
---

# studybot-memory

StudyBot-only memory for a second Hermes install. No personal contacts, no credentials.

## When to Use

- Continuing StudyBot / Blackboard work on another machine.
- Don't use for: general user memory or other projects.

## Procedure

1. Read `memory/studybot-memory.md` before touching the portal.
2. Install the sibling skill: copy `../studybot-blackboard-automation` into `~/.hermes/skills/autonomous-ai-agents/`.
3. Launch the browser with a debug port, ask the user to sign in, then drive it with `scripts/blackboard_cdp.py`.

Done when: the agent can list course items and statuses without asking for a password.

## Pitfalls

- Never submit assignments or exams. Never type credentials.
- Restarting the browser loses the login.

## Verification

- `statuses()` in `blackboard_cdp.py` returns the course status list.
