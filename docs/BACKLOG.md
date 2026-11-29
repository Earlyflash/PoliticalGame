# Backlog

The backlog is now GitHub issues labelled `idea` (moved from
`ideas/proposed/` on 29 Nov 2026). See `ideas/README.md` for the format and
the rule builds use to pick the next idea.

- [P0: do next](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aopen+label%3Aidea+label%3AP0)
- [P1: soon](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aopen+label%3Aidea+label%3AP1)
- [P2: later](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aopen+label%3Aidea+label%3AP2)
- [P3: someday](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aopen+label%3Aidea+label%3AP3)
- [Parked](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aopen+label%3Aparked)
- [Built](https://github.com/Earlyflash/TheWeightOfOfficeGame/issues?q=is%3Aissue+is%3Aclosed+label%3Aidea)

Within a priority, lower issue numbers go first. To move an idea up, change
its priority label. `scripts/auto/next-idea.sh --all` prints the current
build queue (needs `gh`).
