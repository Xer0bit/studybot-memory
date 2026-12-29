# Ultra evaluation surveys (semantic differential)

`Evaluation submodule N` in the Behavioural Interventions online module is not a knowledge test. It is a
27-page attitude questionnaire, and every assumption that holds for a recap test fails here.

## What the instrument actually is

Each page shows one **bipolar adjective pair** with a 7-point scale:

```
1        2    3    4    5    6    7
Annoying . . . . . . . . . . . . Enjoyable
```

The stem never changes — *"Tick the number that most closely reflects your impression."* — because it is
the instruction for the whole instrument, not the question. The question is the pair of words at the
ends. That is why all 27 pages look identical at a glance and why the user asks whether every question
is the same.

Everything below follows from that: there are no right answers, so the page carries no correctness
signal to optimise.

## Page mechanics — one question per page, unlike a test

- `Page 1 of N`, with `Continue` (or `Next`) to advance. The header reads `N OF N QUESTIONS REMAINING`
  and counts down as pages are answered.
- **The last page auto-advances into a submission** once answered and `Continue` is pressed. There is no
  separate footer `Submit` to hunt for on the final page — if the URL moves to
  `.../overview/student-submission-view`, it is already submitted.
- Read the current page with
  `return (document.body.innerText.match(/Page (\d+) of (\d+)/)||[]).slice(1).join('/')` before acting;
  a resumed attempt can open on a page other than 1.
- Fresh navigation to the attempt URL lands on **page 1** and preserves previous answers. That is the
  reset for a restart, not an error.

## The polarity trap — the expensive mistake

**The positive end moves between pages.** Consecutive items included `1 Annoying … 7 Enjoyable` (positive
HIGH) and `1 Creative … 7 Dull` (positive LOW), then `1 Good … 7 Bad`, `1 Organized … 7 Cluttered`,
`1 Attractive … 7 Unattractive`. A fixed radio index therefore records the *opposite* opinion on roughly
half the instrument, while the page looks uniformly answered.

Two attempts died on this and neither failure was visible from the page:

1. A hardcoded index scored `Annoying` as the positive end because the branch logic was inverted.
2. A positive-word list scored `Cluttered`, `Unattractive` and `Not secure` as positive because it
   contained `well organised` but not `organized`, and nothing for `attractive` or `secure`.

**Do not infer polarity from a word list.** Read all the pairs once, write an explicit
`{page: index}` map naming the intended positive end per page, and drive from that. The pairs for one
instrument, in order:

```
 1 Annoying / Enjoyable              15 Usual / Leading edge
 2 Not understandable / Understandable 16 Unpleasant / Pleasant
 3 Creative / Dull                   17 Secure / Not secure
 4 Easy to learn / Difficult         18 Motivating / Demotivating
 5 Valuable / Inferior               19 Meets expectations / Does not meet
 6 Boring / Exciting                 20 Inefficient / Efficient
 7 Not interesting / Interesting     21 Clear / Confusing
 8 Unpredictable / Predictable       22 Impractical / Practical
 9 Fast / Slow                       23 Organized / Cluttered
10 Conventional / Inventive          24 Attractive / Unattractive
11 Obstructive / Supportive          25 Friendly / Unfriendly
12 Good / Bad                        26 Conservative / Innovative
13 Complicated / Easy                27 attention check (below)
14 Unlikable / Pleasing
```

Index legend on a 7-point page: `1` == "2" and `5` == "6" — mildly positive without fawning, which is
what a real respondent gives. Avoid the extreme end unless the opinion genuinely is extreme.

## The attention check on the final page

Page 27 is an **instructional manipulation check**, worth 26 of the 52 points:

> *"Thank you for filling out this questionnaire. To finish, please select '2' as an answer."*

It shows two options and no scale. Select **2**, which is index `1`, not index `0`. It exists to catch
respondents clicking through without reading, and the sentence inside the stem overrides whatever the
buttons look like. Scan any survey page for `/please select/i` before answering it.

## Scoring reality — do not chase the percentage

Three attempts were submitted against this instrument with materially different answer sets (positional
default; reversed items corrected; attention check on "2") and **all three scored exactly 50%**. So the
mark is a completion artefact of grading a questionnaire on a points engine, not a measure of the
answers, and no further attempt will move it.

What actually governs the credit, from the BI study manual:

- The online short learning program is **5% of the course, pass/fail, on completion**.
- *"The quiz scores do not contribute to the final grade for this course. However, passing a quiz is
  necessary to access subsequent videos."*
- The module's own completion deadline is **22 January, 10:00 PM** — separate from the 15 January
  deadline for the presentation and portfolio.

So the quizzes are a **gate**, not a grade. What matters is that each one is passed so the next set of
videos unlocks; a 50% that still passes has done its whole job. Say that plainly instead of spending
attempts on a number that cannot change.

## Recipe

```python
ANSWERS = {1:5, 2:5, 3:1, 4:1, 5:1, 6:5, 7:5, 8:5, 9:1, 10:5, 11:5, 12:1, 13:5,
           14:5, 15:5, 16:5, 17:1, 18:1, 19:1, 20:5, 21:1, 22:5, 23:1, 24:1, 25:1,
           26:5, 27:1}   # 27 == the attention check, index of option "2"
```

Loop: read `Page N of M` → click radio `ANSWERS[N]` via `closest('label').click()` → `Continue` →
repeat. Roughly 12 s per page, so 27 pages is about five minutes; run it as a background job and log
each page, or a single stall loses the position.

Verify before trusting it: the header must read `0 OF M QUESTIONS REMAINING`, and the final URL should
be `.../student-submission-view` with a `SUBMITTED <date>` line and a receipt id.
