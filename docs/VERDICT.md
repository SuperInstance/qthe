# Was it worth rebuilding?

Yes, but a small part of it. This page says which, for whoever comes next.

## Kept

**The byte.** Two bits which way, six bits how much. Every byte from the first version means the same here.

**The fourth state.** The first specification had it: Abstain does not add to the balance, it goes into a channel of its own. That was the good idea. It called this channel *imaginary* and used it to move signals between far cells. We read it as what an abstention is: weight that has not spoken. With that reading the second channel becomes a bound, and a bound can be proven.

**The habit of writing down what failed.** Of the claims that the first version tested, most died, and it says so.

## Left behind

| | What the first version found | Why it is not in the new one |
|---|---|---|
| The table of 64 slots (the *wormholes*) | It connects far cells: 8 of 8 pairs with it, 0 of 20 trials without | Without it there was no way at all for a signal to cross, so this shows that a table is a table. When many write, the reader mostly hears the wrong writer: the right one in 7% of cases with 16 writers, and in about 0% with 272. An ordinary map from key to writers has neither problem |
| One byte instead of two saves 47% | True | It is arithmetic: 10 reads and writes instead of 19. It holds for any two fields that fit in a byte. We keep it as a convenience, not as a discovery |
| The scale log₂ 3 | No effect on whether a link forms. Died | It only sets how fast |
| A threshold at π/4 | Died | |
| Self-repair | Died | Nothing in the rule can repair |
| Two-level tables | Died, 11 times worse | |
| Task arbitration on the grid | Mostly died | |
| The grid that updates itself | Runs the same everywhere, to the byte. That is real, and an outside rebuild confirmed it | We found nothing that it does better than something simpler |
| Rounds of language models judging each other | See `first/situations/` | A different subject. Some of it may deserve a repo of its own |

The figures are the first version's own, from `first/docs/CLAIM-VERDICTS.md`. We ran its tests and its receipt checks again, and they pass. We did not repeat its experiments.

## What went wrong, as far as one can see

The first day's specification fits on two pages. The question it never asked was *compared with what?* An experiment that switches the new part off and finds that nothing happens does not show that the new part is good. It shows that nothing else was there. Later rounds were careful, sealed and repeatable, and built on that.

**For the next navigator:** put the plainest thing that could do the job beside your idea, on the first day.

## Not tried

- A deep network with many layers. The doubt grows with each layer, and we expect it to become useless after a few. The tests show how much is lost after two.
- Weights that are themselves not known. They work (a cell may be Abstain), but we have no use for them yet.
- Hardware. The two bits and the six bits would make a very small adder.
