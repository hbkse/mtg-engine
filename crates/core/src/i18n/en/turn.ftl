# The turn: steps and phases (rule 500.1) and the turn tracker
# (queries::turn_view).

## Steps and phases, as rules text names them.

step-untap = untap step
step-upkeep = upkeep step
step-draw = draw step
step-precombat-main = precombat main phase
step-beginning-of-combat = beginning of combat step
step-declare-attackers = declare attackers step
step-declare-blockers = declare blockers step
step-first-strike-combat-damage = first-strike combat damage step
step-combat-damage = combat damage step
step-end-of-combat = end of combat step
step-postcombat-main = postcombat main phase
step-end = end step
step-cleanup = cleanup step

phase-beginning = beginning phase
phase-precombat-main = precombat main phase
phase-combat = combat phase
phase-postcombat-main = postcombat main phase
phase-ending = ending phase

## The turn tracker (queries::turn_view): short labels.

step-label-untap = Untap
step-label-upkeep = Upkeep
step-label-draw = Draw
step-label-precombat-main = Main 1
step-label-beginning-of-combat = Combat
step-label-declare-attackers = Attack
step-label-declare-blockers = Block
step-label-first-strike-combat-damage = 1st Strike
step-label-combat-damage = Damage
step-label-end-of-combat = End Combat
step-label-postcombat-main = Main 2
step-label-end = End
step-label-cleanup = Cleanup

# The turn's main phases are numbered in order.
phase-label-main = Main { $number }
phase-label-beginning = Beginning
phase-label-combat = Combat
phase-label-ending = End

# A phase or step added to the turn (rules 500.8-500.11).
added-main-phase = additional main phase
added-beginning-phase = additional beginning phase
added-combat-phase = additional combat phase
added-ending-phase = additional ending phase
# $step is a step's name ("upkeep step").
added-step = additional { $step }

# Rule 500.7: whose extra turn comes next; $more is how many come after.
turn-extra-turn-next = { $more ->
    [0] Extra turn next: { $player }
   *[other] Extra turn next: { $player }, then { $more } more
}
# What's been added to the rest of the turn.
turn-mark-combats = +{ $count } combat
turn-mark-extra-turn = extra turn next
turn-day = Day
turn-night = Night
turn-citys-blessing = City's blessing
turn-monarch = The monarch
turn-initiative = The initiative
turn-enduring-story = Enduring story
# Rule 724.5: who makes a controlled player's choices: $by makes $whose
# (a possessive).
turn-controlled-player = { $person ->
    [you] { $by } make { $whose } decisions
   *[other] { $by } makes { $whose } decisions
}
