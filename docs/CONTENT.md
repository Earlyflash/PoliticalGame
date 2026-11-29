# Content schema

All game content lives in `content/`. Files are TOML and unknown fields are
rejected, so typos fail loudly. Run `polsim validate` after every edit.

## `world.toml`

```toml
[game]
title = "The Weight of Office"
country = "the Republic of Calder"
leader_title = "President"      # default "President"
turn_label = "Quarter"          # default "Quarter"
turns_per_term = 12
terms = 2
win_threshold = 50.0            # vote share needed to be re-elected
election_noise = 3.0            # +/- random swing on election day

[[stats]]                       # national meters
id = "treasury"                 # snake_case, unique across everything
name = "Treasury"
description = "Tooltip text"
start = 40
min = 0                         # default 0
max = 100                       # default 100
per_turn = -1                   # drift...
drift_every = 1                 # ...applied every N turns (default 1)
fail_below = 0                  # game over at or below (optional)
fail_above = 100                # game over at or above (optional)
fail_text = "Shown on game over"

[[factions]]                    # same fields as stats, plus:
weight = 3.0                    # share of the electorate

[[advisors]]
id = "finance"
name = "Ines Moravec"
role = "Minister of Finance"
faction = "business"            # optional
```

**Elections**: at the end of each term, vote share = weighted mean of faction
approval (+ noise). Below `win_threshold` → game over. Surviving all terms is
the win condition ("retired").

## `dilemmas/*.toml`

Any number of files, any sub-folders. Group by theme.

```toml
[[dilemma]]
id = "port_strike"
title = "The Docks Fall Silent"
advisor = "labour"              # optional, must exist in world.toml
tags = ["economy", "labour"]
weight = 10                     # relative draw chance (default 10)
once = true                     # default true; false = repeatable
cooldown = 4                    # min turns between repeats (repeatable only)
followup_only = false           # true = only reachable via `followup`
text = """2-4 sentences."""
requires = { min_turn = 3, max_turn = 20, flags = ["x"], not_flags = ["y"],
             min = { stability = 20 }, max = { treasury = 25 } }

[[dilemma.options]]             # 2-4 options
label = "Meet their demands"
description = "Optional small print under the button"
outcome = "Shown after choosing (defaults to label)"
effects = { treasury = -8, workers = 10 }
set_flags = ["caved_to_unions"]
clear_flags = []
delayed = [{ in_turns = 4, text = "Why this happened", effects = { economy = -3 } }]
followup = "port_strike_return" # queue another dilemma...
followup_in = 4                 # ...this many turns later (default 1)
requires = { ... }              # option hidden unless met
```

### Mechanics notes

- Effects are clamped to `[min, max]`; the UI shows the *actual* change.
- Followups take priority over random draws when due.
- Flags are the way to build story chains and remember past choices.
- If no dilemma is eligible, the turn passes quietly — `polsim balance`
  will show this as shorter-than-expected games, so add content.

## Validator checks (`polsim validate`)

Errors: duplicate/invalid ids, unknown meters/advisors/followups, flags that
are required but never set, < 2 options, start outside bounds or past a fail
line, empty text, bad turn ranges.

Warnings: overlong text/labels, > 4 options, options with no consequence,
unreachable followups, every option gated, **Pareto-dominated options**
(one option is at least as good on every meter — not a real dilemma).
