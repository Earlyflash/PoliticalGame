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

## [0.0.3] - 2026-12-01

### Added

- Breaking news: some crises (the Ransom Note, the River at Varn and Forty
  Ventilators) now arrive as a newspaper that spins onto the desk, with a
  countdown. Hesitate too long and events decide for you. Countdowns pause
  with the game, and "Countdown timers" in Options turns them off.
- Two more ministers can turn on you. Dr. Oskar Lind signs a doctors' open
  letter warning the hospitals are "one bad winter from collapse", and Aldo
  Fenn, your Chief of Staff, is seen with a backbencher gathering names for a
  leadership challenge. Winning that contest or funding Lind's winter plan
  comes back up when Moravec or Halloran turn against you later.
- Housing, pensions and same-sex marriage now echo later in your term. Rent
  controls or public homes come up in the nurses' pay ballot, loosened
  planning rules show up in the flood-insurance crisis, a raised pension age
  or a two-tier pension comes back in the teachers' strike, and the marriage
  vote colours the drought briefing and the trade bloc talks.
- The nation's meters are now brass dial gauges, with a red danger arc and
  a green arc for good health. With hidden stats the needle rests in the
  middle of a band and the dial shows its word.
- The chronicle is a ruled notebook with a spiral binding, written in ink.
- A "Classic" switch in the top bar (or `--classic`) brings back the plain
  layout: bars, a plain card and a plain chronicle, without the office,
  folder, notebook or gauges. The pollsters are then on a button by the
  meters.
- A digital arc of four dilemmas: hackers hold the health records to ransom,
  intelligence blames Durmark but can't prove it, a deepfake of a minister
  spreads before a by-election, and a firm offers a secret algorithm to catch
  benefit fraud. Earlier choices (surveillance powers, the Durmark standoff)
  change how they play out.
- A honeymoon after winning an election: every sitting minister's
  confidence rises.
- Coalition government now has consequences. If you need partners to govern,
  the junior partner names its price, vetoes one of your bills, and if you
  break with it you face a motion of no confidence.
- Election night now has a results map of Calder: five regions (the
  capital, Selm and the coast, the Varn valley, the northern mill towns and
  the Kessel border) colour in one at a time as they declare, in the colour
  of the party that carried them, with a running list of who won where.
- A big swingometer beside the map swings from your last result (or your
  standing when you took office) to tonight's vote, wobbling while the count
  is on. Click to skip to the final result.
- When your time in office ends, a chart shows your projected vote and every
  meter quarter by quarter, with the elections and ministers' resignations
  marked. Click a line's name to show or hide it, and hover for the numbers
  in any quarter. Saves now record this history as you play.
- Harbour Rise: after a gang massacre in Selm, the Interior minister asks for
  emergency powers. Grant them, limit them, fund prevention instead, or broker
  a quiet truce. Full powers come back ninety days later as a vote on renewing
  them, and the prisons remember both the sweep and the truce.
- A guided first game: during your first three quarters, short notes point at
  one thing at a time (the nation's dials and their fail lines, your cabinet,
  the re-election gauge, the factions and the chronicle). Skip them whenever
  you like; once finished or skipped they don't come back.
- "How to play" on the title screen: what you are trying to do, how a quarter
  works, how you lose and how you see the country.
- Election night shows the chamber: a hemicycle of 151 seats that fills in
  party by party as results declare, with the majority line at seat 76, your
  party and partners outlined, and a legend of votes, seats and the change
  since the last election. Click the chart to skip the count.
- History will judge you: the game-over screen now has three rival accounts
  of your time in office, from an admiring biographer, a hostile opposition
  paper and a school textbook written a generation later. Each picks out
  the decisions that defined you and the state you really left the country
  in. `polsim play` prints them at the end too.
- The Ledger convictions: hundreds of Calder Post branch managers were jailed
  for money a faulty accounts system invented. Quash every conviction by law,
  fast-track the appeals, or pay compensation first; a few quarters later the
  inquiry finds the Post's board and a former minister from your own party
  knew, and you decide whether to prosecute, wait, claw back bonuses or settle.
  Prosecuting comes back to haunt a later cabinet scandal.
- Ministers now act on their own agendas. One you keep overruling for three
  quarters in a row turns disloyal and starts working against you: Ines
  Moravec briefs the papers, Tomas Brand leaks a classified memo, Petra
  Halloran breaks ranks at the union congress. Sack them, buy them back, or
  face them down.
- A minister who stays firmly on side becomes a loyal ally. Amara Vos may
  offer to take the blame for a scandal that is really yours.
- Ministers have hidden personal agendas. A loyalist tells you the truth, a
  careerist keeps quiet about the risks of whatever is popular, and a plotter
  lets you walk into the option that hurts you most. You learn who to trust
  from how their advice turns out; the end of the game reveals who was who
  (`polsim play --reveal` shows them from the start).
- Name cards on the cabinet table: each minister's card shows a pixel-art
  icon for their ministry, their name and the ministry they run, edged in
  their colour while they speak.
- A second minister scandal: Foreign Minister Mira Castell's husband holds
  shares in the Durmark shipping firm her treaty helps. Stand by her and
  her leaked messages come next.
- Four new dilemmas about everyday life: a teachers' strike before exams,
  a winter of doubled heating bills, facial-recognition cameras at Calder
  Central, and a supervised drug-use room on Kade Street.
- The morning papers: under each decision's front page, two rival papers,
  the left-leaning Daily Beacon and the right-leaning Calder Sentinel, give
  their own headline on it. They praise, wait and see or attack depending
  on whose side the choice was on and how the Press treats you, so a
  hostile press shows on both papers. The terminal game prints them too.
- "Eighteen": once the Durmark crisis has turned tense, the army chief asks
  for national service to return. Draft every eighteen-year-old, hold a
  ballot, pay volunteers, or buy drones and lean on allies. Conscription
  echoes later at the Kessel front line and on Liberty Square.
- Content authors can gate a dilemma on any one of several flags with
  `requires = { any_flags = [...] }`.
- The marsh ruling: a court freezes nine thousand homes to save the Ostra
  marshes from farm runoff. Buy out the farms, pay them to change, cut the
  nature law or keep the freeze. Buyouts can bring tractors onto the capital's
  ring road and a new farmers' party, the Furrow, that offers you a pact.
- When a minister resigns, a named successor takes the seat, announced on the
  report card with a one-line bio. They start with a fresh relationship (no
  inherited grudge or loyalty), while the resignation still counts toward
  bringing the government down.
- Your office now sits behind the game screen in pixel art: a panelled wall,
  a tall curtained window onto the capital at night, the Calder flag on its
  pole, and your desk along the bottom with a reading lamp, the telephone and
  an in-tray of papers. At wider windows the window and flag stand either
  side of the card.
- An options screen, from the title menu and the pause menu, with three
  tabs. Video: window mode (windowed, borderless or fullscreen), window
  size, text and UI size, and VSync. Audio: master, music, effects and voice
  volume and mute, ready for when the game has sound. Gameplay: hidden
  stats, advisor estimates, chronicle, classic layout and countdown timers.
- Settings are saved as you change them and applied the next time you
  start the game, including the checkboxes on the top bar.
- Press Escape during play for a pause menu: resume, save, options (hidden
  stats, advisor estimates, chronicle, fullscreen), return to the title or
  quit to the desktop. Leaving asks first and reminds you the game is saved.
- The press plays back. The Daily Beacon and the Calder Sentinel now dig for
  the things you hoped stayed buried (a paid ransom, a shielded informant,
  the Dorn report, the Interior's snooping) and may run them, which puts
  "The Story Breaks" on your desk. Which paper runs what depends on its
  slant, its appetite for scandal and how it feels about you.
- A press office on the phone: once a quarter, grant a paper an interview,
  hand it a story about the opposition, or attack it in public. Each has a
  cost, and papers you court print kinder headlines.
- Two new dilemmas that follow from it: a newspaper owner offering a truce,
  and the opposition tracing a leak back to your office.
- "No Room at Harl": Calder's prisons are full. Release prisoners early, rent
  cells in Talvara, build a jail on an old army base, or stop jailing short
  sentences. Each has a cost that may only show up later.
- "The Released Man": if a prisoner freed early reoffends, the victim's family
  and the papers come for your early-release scheme.
- Replay files for bug reports: every finished game leaves
  `last-game.replay.json` next to the save (seed, content version and every
  decision and poll). Attach it to a bug report and it rebuilds your game
  exactly.
- `polsim replay <file>` prints a recorded game turn by turn, and
  `polsim play --record <file>` records a terminal game.
- `leader --replay <file> --autoplay N` steps through a replay to any turn,
  so a screenshot can be taken there.
- "Sleep on it": put a decision off for two quarters instead of answering it
  now. Being seen to dither costs some stability and press at once, and
  when the paper comes back every option hurts more. Each decision can only
  be put off once, and real crises (a bomb plot, a flood, a no-confidence
  vote) can't wait at all.
- Starting scenarios: pick which Calder you take over on the title screen.
  "A fresh mandate" is the usual game; "A steady hand" is a gentler first
  term with fuller coffers, calmer streets and a trusting cabinet; "After
  the crash" starts with a bare treasury and angry workers; "A fragile
  coalition" gives you a restless press and a Finance Minister who wanted
  your job. Saves and replays remember the scenario.
- Voices from the street: after each decision the morning paper quotes two
  or three ordinary people from the groups it moved most (a docker in Selm,
  a dairy farmer in the Varn valley), each with a small pixel portrait,
  their name and job, and a mood colour. The angriest leads, in the biggest
  card. Some decisions have their own lines.
- A new digital dilemma, "Too Young to Scroll": a grieving family's campaign
  wants social media banned for under-16s. Ban it with ID checks for every
  adult, leave enforcement to the platforms, ban phones in schools instead, or
  trust teenagers to cope. Earlier surveillance and face-scanner choices
  colour the argument, and a ban comes back a year later when the regulator
  reports that children moved to apps nobody can see.
- A new economy dilemma, "Varn Water Runs Dry": the indebted private water
  company that has been pouring sewage into the Varn can't pay its debts.
  Bail it out on conditions, take it into state administration, let its
  creditors take the loss, or let it put bills up. The drought and climate
  dilemmas remember what you chose.
- The dry years: three new dilemmas follow The Dry Summer on the Varn. A third
  dry year forces bans, metering, a desalination plant or water bought from
  Durmark; then you decide who gets a shrinking allocation (farms, factories
  or households), and finally what Calder's plan for a hotter climate is.
  Earlier choices in the drought, the flood arc and the Oskel dam all echo
  through it.

### Changed

- Decisions now play out in the cabinet room: every minister sits side by
  side at a pixel-art table, and whoever speaks on the option you pick says
  their piece in a speech bubble above their head. Ministers who resign
  leave an empty chair.
- The main screen is calmer: every option of a dilemma now fits on a
  1280×720 screen as a compact card showing the faces of the ministers for
  and against. Click an option to hear their arguments, then press
  **Decide** to commit.
- The side panel shows the nation's stats, plus only the factions and
  ministers close to trouble. Faction approval and cabinet confidence open
  in full with a click, and every bar's tooltip says what it does to the
  game (for example, when it brings the government down).
- The chronicle is hidden by default. Turn it on with the **Chronicle**
  box in the top bar.
- Brighter text and clearer panels for legibility.
- The starting scenarios have moved off the title menu onto their own
  "Choose your start" screen after "Take the oath". Each start is labelled
  Easy, Normal or Hard and says plainly what makes it so.
- Each dilemma now arrives as an opened manila cabinet folder on your desk,
  and its options are numbered paper slips. The option you pick gets a red
  "CHOSEN" rubber stamp before you decide.
- New games start with hidden stats on: meters read as words and arrows
  instead of numbers, as your ministers would describe them. The "Hidden
  stats" toggle still switches to exact numbers, and `leader --show-stats`
  starts with numbers shown.
- Joining the Northern Trade Bloc and fast-tracking refugee doctors now
  carry real costs, so they are no longer the obvious choice.
- The report after each decision is now the next morning's front page of
  *The Calder Courier*: the dilemma as the kicker, your choice as the
  headline, the outcome as the standfirst and each consequence as a line of
  the story. Exact changes sit in a small "The numbers" box (left out when
  stats are hidden). Delayed consequences and echoes of earlier decisions
  run as follow-up stories, the ministers' mood as "Cabinet corridors", and
  election night as a TV graphic set into the page.
- The telephone on your desk now rings the pollsters: click it (or "Ring the
  pollsters" under the faction meters) to open a small window with the latest
  poll and the buttons to commission another. The polls no longer sit inside
  the faction list, where they were easy to miss.
- Minister portraits and the title scene now stay crisp at any UI scale or
  hi-DPI setting (150%, 200% and so on), instead of only at whole-number
  display scales.
- The game's art is built into the program, so a portrait missing from the
  `content/` folder no longer falls back to initials. Dropping a PNG into
  `content/portraits/` still replaces one.
- The top bar now shows your **re-election chance** on a small swingometer:
  the line at the top is a majority, the needle shows the seats your
  government would hold, and the percentage is how often you keep office
  across the swing the campaign and the quarters left could still bring.
  Hover it to see the projected vote and what is costing you most. With
  hidden stats it reads ahead, too close to call or behind.

### Fixed

- The cabinet table and seats no longer jump up and down as you pick
  different options: the room keeps space for the longest speeches of the
  whole dilemma, and shorter speech bubbles hang down from the top of it.
- Your party is now marked with a ★ everywhere parties appear: the top bar
  (which spells out "Your party: Civic Union" on the first turn), the
  election results, where your row is bold and labelled "your party", and
  the opinion poll, whose vote line now names your party.
- In the cabinet room, two neighbouring ministers' speech bubbles no longer
  push one bubble sideways off its speaker; bubbles narrow instead so each
  sits over the minister who is talking.
- "One Dose": the lines about Mila's father and Edvin Raske's offer now say plainly what they mean.
- The game no longer crashes when the window is very narrow at a large UI
  scale.
- "The Dry Summer" no longer reads like a different river when it follows the
  Varn floods: the briefing now says it is the same Varn, and if you flooded
  the valley farms, those farmers say the state owes them the water.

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

