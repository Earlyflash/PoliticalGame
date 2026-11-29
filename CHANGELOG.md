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

### Changed

- The Selm docks strike is a harder call: the phased compromise can now
  unravel into wildcat walkouts or lose freight to Durmark, and standing back
  can end in a docker's death. The rest of the Selm arc (the rail strike, the
  nurses' ballot, Emil Varga's mother) now turns up far more often.
- The central bank standoff is now a real choice: leaning on the governor in
  private spares mortgage holders and farmers straight away, at the risk of
  an inflation spiral that costs Calder its economy and its credibility
  abroad, so respecting the bank's independence is no longer the obvious
  answer.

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

### Changed

- The Wilk inquiry can no longer be quietly buried. Redacting the report
  costs you your Justice Minister and is likely to leak, so publishing in
  full or sacrificing your chief of staff are real choices, and Wilk's
  tell-all memoir now turns up in more careers.
