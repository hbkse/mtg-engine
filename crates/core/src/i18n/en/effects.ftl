# The effects shown by the players (queries::effects_view): durations,
# emblems, delayed triggers, effects on players.
#
# Values used throughout: $player is a player in words ("you", "your
# opponent", a name); $person is "you" when that player is the reader,
# else "other", for the verb's form; $whose is a player's possessive (an
# effects-possessive message); $name is a card name.

# A player's possessive: "your", "your opponent's", "Ann's".
effects-possessive = { $person ->
    [you] your
   *[other] { $player }'s
}

## How long an effect lasts (rule 611.2).

effects-duration-end-of-turn = until end of turn
effects-duration-end-of-combat = until end of combat
effects-duration-until-resolved = while it resolves
effects-duration-rest-of-game = for the rest of the game
effects-duration-for-as-long-as = for as long as its duration lasts
effects-duration-while-attached = for as long as { $name } stays attached
effects-duration-until-next-turn = until { $whose } next turn
effects-duration-until-cast = until { $name } is cast
effects-duration-until-end-of-next-turn = until the end of { $whose } next turn
effects-duration-while-on-battlefield = for as long as { $name } remains on the battlefield
effects-duration-until-turned-face-down = until { $name } is turned face down
effects-duration-while-controlled = { $person ->
    [you] for as long as { $player } control { $name }
   *[other] for as long as { $player } controls { $name }
}
effects-duration-while-monarch = { $person ->
    [you] for as long as { $player } are the monarch
   *[other] for as long as { $player } is the monarch
}
effects-duration-while-matches = for as long as { $name } stays as it is
effects-duration-through-next-untap = through { $whose } next untap step
effects-duration-through-controller-untap = through its controller's next untap step
effects-duration-through-next-untaps = through { $whose } next { $steps } untap steps
effects-duration-through-controller-untaps = through its controller's next { $steps } untap steps
effects-duration-until-next-untap = until { $whose } next untap step
effects-duration-until-controller-untap = until its controller's next untap step
effects-duration-until-next-upkeep = until { $whose } next upkeep
effects-duration-until-end-of-next-upkeep = until the end of { $whose } next upkeep
effects-duration-this-turn-and-next-turn = this turn and next turn
effects-duration-until-a-player-casts = until a player casts { $what }
effects-duration-until-next-end-step = until the next end step
effects-duration-during-next-turn = during { $whose } next turn
effects-duration-during-next-combat = during { $whose } next combat phase
effects-duration-during-added-combat = during the additional combat phase
effects-duration-while-it-resolves = while { $name } is resolving
effects-duration-this-turn = this turn

## Abilities a player has (rule 113.1b), without their subject.

effects-player-cant-gain-life = can't gain life
effects-player-cant-get-counters = can't get counters
effects-player-cant-get-counters-of-kind = can't get { $kind } counters
effects-player-no-maximum-hand-size = { $person ->
    [you] have no maximum hand size
   *[other] has no maximum hand size
}
effects-player-cant-play-from-hand = { $person ->
    [you] can't play cards from your hand
   *[other] can't play cards from their hand
}
effects-player-any-type-for-one-mana-cost = may spend mana as though it were mana of any type to pay one spell's mana cost
# $what is a filter with its article ("a creature spell").
effects-player-cant-cast = can't cast { $what }
effects-player-cant-play-lands = can't play lands
effects-player-cant-play-lands-from-graveyards = can't play lands from graveyards
effects-player-cant-cast-from-graveyards = can't cast spells from graveyards
effects-player-plays-from-other-graveyards = may play lands and cast spells from other players' graveyards as though they were in their own
effects-player-cant-search-libraries = can't search libraries
# Rule 116.2d: paid to ignore a permanent's effect this turn.
effects-player-ignores-effect = { $person ->
    [you] ignore an effect
   *[other] ignores an effect
}
# Rule 724.1: $whom is the player controlled ("your opponent").
effects-player-controls = { $person ->
    [you] control { $whom }
   *[other] controls { $whom }
}
# Rule 701.38a.
effects-player-chooses-votes = { $person ->
    [you] choose how players vote
   *[other] chooses how players vote
}
# An ability given to a player, as a sentence: $what is an
# effects-player-* message, $duration an effects-duration-* one.
effects-player-ability-text = { $player } { $what } { $duration }.

## What a spell gains from an effect waiting for it (rule 611.2f).

effects-next-spell-cant-be-countered = can't be countered
effects-next-spell-flash = may be cast as though it had flash
# $cost is a cost in words ("Pay 3 life").
effects-next-spell-alternative-cost = may be cast for this cost rather than its mana cost: { $cost }
effects-next-spell-gains-an-ability = gains an ability
# $ability is the ability in words.
effects-next-spell-gains = gains { $ability }
# $what is a filter without its article ("creature spell"); $gains is an
# effects-next-spell-* message.
effects-next-spell = { $person ->
    [you] The next { $what } { $player } cast this turn { $gains }.
   *[other] The next { $what } { $player } casts this turn { $gains }.
}

## Labels and texts.

effects-label-next-spell = Next spell
effects-label-until-end-of-turn = Until end of turn
effects-label-emblem = Emblem
# Rule 114: $source is the name of what created the emblem.
effects-label-emblem-from = Emblem ({ $source })
effects-label-delayed-trigger = Delayed trigger
effects-label-waiting-trigger = Waiting trigger
# Rule 603.3.
effects-when-triggered = Waiting to go on the stack
# Rule 702.179: a player's speed, 1 to 4.
effects-label-speed = Speed { $speed }
# An object's abilities, one per line: $first is the first, $rest the
# others (themselves an effects-ability-lines message).
effects-ability-lines =
    { $first }
    { $rest }

## Rule changes kept on a player (rule 500.11).

# Rule 500.7: after the player's next turn.
effects-label-extra-turn-after-next = Extra turn after the next
effects-extra-turn-after-next = { $person ->
    [you] After { $whose } next turn, { $player } take an extra turn.
   *[other] After { $whose } next turn, { $player } takes an extra turn.
}
effects-label-skips-turns = { $count ->
    [one] Skips next turn
   *[other] Skips next { $count } turns
}
effects-skips-turns = { $person ->
    [you] { $count ->
        [one] { $player } skip { $whose } next turn.
       *[other] { $player } skip { $whose } next { $count } turns.
    }
   *[other] { $count ->
        [one] { $player } skips { $whose } next turn.
       *[other] { $player } skips { $whose } next { $count } turns.
    }
}
effects-label-skips-combats = { $count ->
    [one] Skips next combat phase
   *[other] Skips next { $count } combat phases
}
effects-skips-combats = { $person ->
    [you] { $count ->
        [one] { $player } skip { $whose } next combat phase.
       *[other] { $player } skip { $whose } next { $count } combat phases.
    }
   *[other] { $count ->
        [one] { $player } skips { $whose } next combat phase.
       *[other] { $player } skips { $whose } next { $count } combat phases.
    }
}
# $step is a step's name ("upkeep step").
effects-label-skips-step = Skips next { $step }
effects-skips-step = { $person ->
    [you] { $player } skip { $whose } next { $step }.
   *[other] { $player } skips { $whose } next { $step }.
}

## When a delayed triggered ability triggers (rule 603.7).

effects-at-next-end-step = At the beginning of the next end step
effects-at-end-of-combat = At end of combat
effects-at-next-upkeep = At the beginning of the next upkeep
effects-at-next-cleanup = At the beginning of the next cleanup step
effects-at-lose-control = { $person ->
    [you] When { $player } lose control of it
   *[other] When { $player } loses control of it
}
# $what is a filter with its article ("a creature spell").
effects-at-next-cast = { $person ->
    [you] When { $player } next cast { $what } this turn
   *[other] When { $player } next casts { $what } this turn
}
effects-at-tap-for-mana = { $person ->
    [you] This turn, whenever { $player } tap { $what } for mana
   *[other] This turn, whenever { $player } taps { $what } for mana
}
effects-at-anyone-taps-for-mana = This turn, whenever a player taps { $what } for mana
effects-at-leaves = When it leaves the battlefield
effects-at-dies-or-exiled = When it dies or is put into exile
effects-at-dies = When it dies
effects-at-exiled = When it's put into exile
effects-at-whenever = Whenever its event happens
effects-at-next-time = The next time its event happens
# $step is a step's name ("upkeep step").
effects-at-next-step = At the beginning of the next { $step }
effects-at-next-step-of = At the beginning of { $whose } next { $step }
effects-at-next-step-of-that-player = At the beginning of that player's next { $step }
effects-at-end-step-of-next-turn = At the beginning of the end step of { $whose } next turn
effects-at-step-of-next-turn = At the beginning of the { $step } of { $whose } next turn
effects-at-step-of-next-turn-of-that-player = At the beginning of the { $step } of that player's next turn
effects-at-end-step-of-extra-turn = At the beginning of the end step of the extra turn
effects-at-beginning-of-added-combat = At the beginning of the additional combat
effects-at-next-end-step-of = At the beginning of { $whose } next end step
effects-at-next-end-step-of-that-player = At the beginning of that player's next end step
# A delayed trigger without printed text: $when is an effects-at-*
# message, $effect what it does in words.
effects-delayed-text = { $when }, { $effect }.

## What the designations and counters players have do.

# Rule 726.2.
effects-monarch =
    At the beginning of the monarch's end step, that player draws a card.
    Whenever a creature deals combat damage to the monarch, its controller becomes the monarch.
# Rule 727.2.
effects-initiative =
    Whenever a player takes the initiative and at the beginning of their upkeep, they venture into Undercity.
    Whenever one or more creatures a player controls deal combat damage to the player who has the initiative, their controller takes the initiative.
# Rule 702.179d.
effects-speed = Whenever one or more opponents lose life during your turn, if your speed is less than 4, your speed increases by 1. This happens only once each turn.
# Rule 704.5c.
effects-poison = A player with ten or more poison counters loses the game.
# Rule 729.1.
effects-rad = At the beginning of that player's precombat main phase, they mill a card for each rad counter they have. For each nonland card milled this way, they lose 1 life and a rad counter.
