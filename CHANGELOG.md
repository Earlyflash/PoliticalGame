# Changelog

All notable user-facing changes to The Weight of Office are recorded here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and releases are tagged with [Semantic Versioning](https://semver.org/)
(`v0.1.0`, `v0.2.0`, ...).

Don't edit this file in a PR. Each PR adds its own fragment to
[`changes/`](changes/README.md) instead, so parallel PRs never touch the same
lines. `scripts/prepare-release.sh` folds the fragments in under the new
version and deletes them; `scripts/changelog.sh` previews what is unreleased.

## [Unreleased]

## [0.0.2] - 2026-11-30

### Added

- A new title screen: the Calder parliament at dusk in animated pixel art,
  with a setting sun, twinkling stars, drifting clouds, parallax skylines,
  waving flags and people crossing the square. "Press any key" opens the
  main menu, which you can drive with the mouse or the arrow keys and Enter.

### Changed

- Elections are now a real multi-party contest. Your approval turns into
  votes for the Civic Union against four opposition parties, votes become
  seats in a 151-seat parliament, and you stay in office if you can command
  76 seats, alone or with partners who still trust you. 38% can be a win;
  the election card shows every party's votes and seats, the coalition you
  formed or failed to form, and the two factions that cost you most.
- The projected vote, polls and the terminal game now show your party's
  share of the vote rather than an average of faction approval.

## [0.0.1] - 2026-11-29

### Added

- The flood season: a three-dilemma arc in which the Varn bursts its banks.
  Choose who gets flooded, who pays to rebuild, and whether to dam the river.
- Tester builds: each release on GitHub has a Windows zip and a Linux tar.gz
  with a README on how to run the game and report bugs.
- Ministers appear as pixel-art characters. Briefings and advice are shown as
  speech bubbles: green from the left when a minister backs an option, red
  from the right when they oppose it. Placeholder portraits for now; drop a
  PNG into `content/portraits/` to replace one.
- Save and continue: the game autosaves after every decision, and the title
  screen offers **Continue** to resume on the same quarter and dilemma. The
  save is cleared when the game ends. Saves live in `~/.local/share/the-weight-of-office/`
  (Linux) or `%APPDATA%\the-weight-of-office\` (Windows).
- Cabinet advice: ministers argue for and against each option from their brief.
- Unintended consequences: delayed effects that can land quarters later, shown
  with "because of ..." so you can see what caused them.
- Linked decision tree: earlier choices set flags that later dilemmas read.
- First playable prototype: the Republic of Calder, a dilemma each quarter, a
  coalition to keep together and two terms to survive. Desktop GUI (`leader`)
  for Windows and Linux, plus a terminal player in `polsim`.
- "Hidden stats" toggle on the title screen and in the top bar (or
  `--hidden-stats`): meters show words and a stepped bar ("Treasury:
  strained", "Business: restless") instead of numbers, changes show as
  arrows (▲▲, ▼) and the vote projection becomes "ahead", "too close to
  call" or "behind". Content can set its own words per meter with `bands`.
- Four new dilemmas of conscience, where there is no clearly right answer: a
  kidnapped aid worker and a ransom, a rich donor who wants his daughter moved
  up the transplant list, an informant who once committed a murder, and one
  dose of a drug with two patients who need it. Choices come back later, and
  some of them link to each other.
- Opinion polls. With hidden stats on, commission a poll from the left
  panel to see each faction's approval and your vote as a figure with a
  margin of error ("Workers 63% ±3"): a free street poll once a year (±6),
  a standard poll (±3, costs Treasury) or a private poll (±1, costs more).
  One poll a quarter; old polls fade out.

### Changed

- The central bank standoff is now a real choice: leaning on the governor in
  private spares mortgage holders and farmers straight away, at the risk of
  an inflation spiral that costs Calder its economy and its credibility
  abroad, so respecting the bank's independence is no longer the obvious
  answer.
- The Selm docks strike is a harder call: the phased compromise can now
  unravel into wildcat walkouts or lose freight to Durmark, and standing back
  can end in a docker's death. The rest of the Selm arc (the rail strike, the
  nurses' ballot, Emil Varga's mother) now turns up far more often.
- The Wilk inquiry can no longer be quietly buried. Redacting the report
  costs you your Justice Minister and is likely to leak, so publishing in
  full or sacrificing your chief of staff are real choices, and Wilk's
  tell-all memoir now turns up in more careers.

