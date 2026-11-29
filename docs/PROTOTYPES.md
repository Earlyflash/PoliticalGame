# Prototypes

Three directions for the core experience. They share the same `sim` engine
and content model; they differ in how much the player sees and controls.

## A — "The Desk" (playable now)

Card-by-card dilemmas with hidden consequences. Stats on the left, chronicle
on the right, one decision per quarter. Elections every 12 quarters.

- **Status:** playable in the GUI (`cargo run -p game`) and terminal
  (`polsim play`). 39 dilemmas across 7 linked arcs, explained consequences,
  probabilistic delayed consequences, callbacks to earlier decisions.
- **Question it answers:** is the moment-to-moment decision fun with only
  text and numbers?
- **Toggle:** "Advisor estimates" shows immediate effects. Test both — hidden
  effects feel more tense; visible effects feel more strategic.

## B — "The Cabinet" (merged into A)

Your ministers are characters with their own agendas and loyalty. Each
dilemma comes with two or three ministers each *recommending* a different
option. Siding with a minister raises their loyalty; repeatedly overruling
them leads to resignations, leaks or a leadership challenge.

- **Status:** done and merged into A: per-option advice for/against,
  confidence meters, resignations (hit Press), cabinet-collapse ending.
  Next: ministers with personal arcs (a minister's scandal, a leadership
  challenge from your own finance minister).
- **Question:** do personalities make choices more memorable than numbers?

## C — "The Budget Room" (exploratory)

Between dilemmas, once a year, set a few sliders (tax rate, welfare,
defence, infrastructure). Sliders feed per-turn drift, so policy creates the
pressures that dilemmas then test.

- **Engine work needed:** derived drift (`per_turn` computed from policy
  levels), a policy screen in the GUI.
- **Question:** does a systemic layer add depth or just friction?

## Evaluation

For each prototype: 3 human playthroughs + the balance report. Keep what
makes people say "one more quarter".
