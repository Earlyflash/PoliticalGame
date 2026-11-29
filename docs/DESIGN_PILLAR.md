# Core pillar: you only see the world through your ministers

Political games already exist with sliders (policy dashboards), with story
(branching narratives) and with swipes (quick yes/no cards). The Weight of
Office's hook is different: **there is no raw dashboard.** Every number
reaches you through a minister with an agenda, who may spin it, hide it or
lie. Learning whom to trust is the skill.

## What it means in play

- **Briefings, not meters.** Each quarter, ministers report on their brief:
  Finance on the treasury and economy, Interior on stability, Labour on the
  workers. Each report is a value plus that minister's slant.
- **Agendas shape the slant.** A minister shades the truth toward what they
  want you to do: Finance overstates the deficit to win cuts; Interior
  inflates threats to win powers. A minister with low confidence in you
  may hide bad news or leak it.
- **Trust is earned and lost.** Each minister has a hidden honesty and a
  visible track record: when the truth comes out (an election, a poll, a
  crisis), the game shows how far off their briefing was. Over a career you
  learn who to believe.
- **Other sources cost something.** Polls (0023) give an independent but
  noisy read; the press (0048, 0054) has its own slant; voices from the
  street (0047) are honest but anecdotal. Cross-checking is the skill.
- **The truth still exists.** The sim stays deterministic and keeps exact
  values; only the view is filtered. Bots and `polsim balance` see true
  values, so balance testing is unaffected.

## How existing work fits

| Piece | Role under this pillar |
|---|---|
| Pixel-art ministers and speech bubbles (0006, done) | The briefing *is* the speech bubble: the minister says the number, in character. |
| Hidden stats toggle (0022, done) | Becomes the default view; exact numbers stay as an "easy mode". |
| Polls with error margins (0023) | The main independent check on your ministers. |
| Ministers with their own agendas (0026) | Agendas drive the slant and the leaks. |
| Voices from the street (0047) | Honest, small-sample ground truth. |
| The morning papers (0048) | A slanted outside view; pairs with the press as a player (0054). |
| History books (0052) | The final verdict on what was really true. |
| Real-time cabinet room (0053) | Where conflicting briefings collide live. |

## First step

A small, testable slice before anything else: "briefed values". Add
`honesty` and `agenda` to each advisor in `world.toml`; the sim computes
each minister's reported value for their meters (seeded and deterministic);
the GUI shows the reported value in the minister's bubble and the meters
panel shows only what you've been told. Play 5 games with it on and off and
decide whether it's more fun before building further.

## Open questions

- How often can a minister lie before the player feels cheated rather than
  outwitted? (Show the track record clearly.)
- Should the player ever see true values mid-game? (Probably only through
  events: an audit, an election result, a leak.)
