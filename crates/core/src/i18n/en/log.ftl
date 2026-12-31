# The game log: one message per thing that happened (GameState::log,
# engine/log.rs).
#
# Values, unless a message says otherwise: $player is a player's name;
# $card (and $source, $target, $from, $to and other names of objects) is
# a card's or token's name, or the words for a face-down object
# (log-face-down-*), or an object's id ("#12") when nothing else is
# known; $count, $amount and $n are numbers; $cost and $mana are mana
# symbols ("{2}{U}"); $zone a zone (zone-*); $step a step (step-*);
# $counters counters in words (counters).

## Names.

# What a face-down object is called (rule 708.2).
log-face-down-spell = a face-down spell
log-face-down-creature = a face-down creature
log-face-down-land = a face-down land
log-face-down-card = a face-down card
# A card in a hidden zone (rule 400.2), to a player who doesn't know it.
log-hidden-card = a card
# An ability on the stack, by its source.
log-ability-of = ability of { $source }

## The game.

log-first-turn = { $player } will take the first turn
log-game-begins = the game begins
log-game-restarts = the game restarts
log-mulligans = { $player } mulligans
log-keeps = { $player } keeps
log-reveals-from-opening-hand = { $player } reveals { $card } from their opening hand
log-begins-with-on-battlefield = { $player } begins the game with { $card } on the battlefield
log-concedes = { $player } concedes
log-loses-game = { $player } loses the game
log-wins-game = { $player } wins the game
log-effect-draw = an effect makes the game a draw
log-effect-wins = an effect says { $player } wins the game
log-game-draw = the game is a draw

## Mechanics (keyword abilities and actions).

log-adventure = { $card } goes on an adventure
log-airbent = { $card } is airbent
log-exiled-to-collect-evidence = { $card } is exiled to collect evidence
log-collects-evidence = { $player } collects evidence
# $devoured: the creature sacrificed to $card.
log-devours = { $card } devours { $devoured }
log-sacrificed-as-it-enters = { $sacrificed } is sacrificed as { $card } enters
log-doesnt-enter = { $card } doesn't enter
log-transformed-since = { $card } has transformed since; it doesn't transform again
log-not-double-faced-transform = { $card } isn't double-faced and doesn't transform
# $from and $to: the face's names before and after.
log-transforms = { $from } transforms into { $to }
log-flips = { $from } flips into { $to }
log-enters-flipped = { $card } enters flipped as { $to }
log-becomes-day = It becomes day
log-becomes-night = It becomes night
log-not-double-faced-stays = { $card } isn't double-faced and stays where it is
# $enlisted: the creature tapped for $card.
log-enlists = { $card } enlists { $enlisted }
log-exerted = { $card } is exerted
# $kind: how the card is turned face down.
log-face-down-onto-battlefield = { $player } puts a card onto the battlefield face down ({ $kind ->
    [morph] morph
    [disguise] disguise
    [manifest] manifested
    [cloak] cloaked
   *[stated] with stated characteristics
})
# $what: what the object was called face down; $card: its name.
log-revealed-as = { $what } is revealed: { $card }
log-revealed-stays-face-down = { $what } is revealed and stays face down: { $card }
log-turns-face-up = { $player } turns a face-down permanent face up: { $card }
log-turns-face-down = { $card } is turned face down
log-to-hand-instead = { $card } is put into its owner's hand instead
# $mana: a type of mana (color-*).
log-unspent-mana-becomes = { $player }'s unspent mana becomes { $mana } instead of being lost
log-exiled-to-forage = { $card } is exiled to forage
log-forages = { $player } forages
log-foretells = { $player } foretells a card
# $spell: the inset spell's name; $kind: its subtype ("Adventure",
# "Omen"); $card: the card's own name.
log-cast-as-inset = { $spell } is cast as { AN($kind) } ({ $card })
log-madness-exile = { $card } is discarded into exile (madness { $cost })
log-exiled = { $card } is exiled
# $first, $second: the two cards.
log-cant-meld = { $first } and { $second } can't be melded: they stay in exile
log-miracle-declined = { $player } doesn't reveal { $card }
log-miracle-reveal = { $player } reveals { $card } as they draw it (miracle { $cost })
log-returned-to-hand-as-cost = { $card } is returned to its owner's hand as a cost
log-shuffled-into-library = { $card } is shuffled into its owner's library
log-phases-out = { $card } phases out
log-phases-in = { $card } phases in
log-plots = { $player } plots { $card }
log-suspends = { $player } suspends { $card } with { $count ->
    [one] a time counter
   *[other] { $count } time counters
}
log-becomes-plotted = { $card } becomes plotted
log-becomes-foretold = { $card } becomes foretold
log-becomes-prepared = { $card } becomes prepared
log-becomes-unprepared = { $card } becomes unprepared
log-cast-prototyped = { $card } is cast prototyped
log-exiled-rebound = { $card } is exiled (rebound)
log-encoded = { $card } is exiled encoded on { $creature }
log-exiled-haunting = { $card } is exiled haunting { $creature }
log-riot-counter = { $card } will enter with a +1/+1 counter (riot)
log-tribute-paid = { $player } pays tribute: { $card } will enter with { $count ->
    [one] a +1/+1 counter
   *[other] { $count } +1/+1 counters
}
log-tribute-not-paid = Tribute isn't paid for { $card }
log-enters-with-chosen-counter = { $card } enters with { $counters }
log-riot-haste = { $card } gains haste (riot)
log-unleash-counter = { $card } will enter with a +1/+1 counter (unleash)
# $half: the name of the half cast.
log-cast-as-half = { $card } is cast as { $half }
# A Room's door (rule 709.5): $unlocks is "unlocks" or "locks", $door
# "left" or "right".
log-door = { $player } { $unlocks ->
    [unlocks] unlocks
   *[locks] locks
} the { $door ->
    [left] left
   *[right] right
} door of { $card }
log-ring-tempts = The Ring tempts { $player }
log-ring-bearer = { $card } is { $player }'s Ring-bearer
log-votes = { $player } votes for { $choice }
log-votes-secretly = { $player } votes secretly
log-speed = { $player }'s speed is { $speed }
log-enduring-story = { $player } has an enduring story
log-citys-blessing = { $player } gets the city's blessing
log-becomes-monarch = { $player } becomes the monarch
log-takes-initiative = { $player } takes the initiative
log-exiled-warp = { $card } is exiled (warp)
log-waterbends = { $player } waterbends

## Turns and steps.

# $turn: the turn's number.
log-turn-step = Turn { $turn } ({ $player }): { $step }
log-skips-turn = { $player } skips their turn
log-skips-combat = { $player } skips the combat phase
log-skips-step = { $player } skips the { $step }
log-first-turn-draw-skipped = first turn: draw skipped
log-additional-step = an additional { $step } follows this one
log-additional-steps = { $count } additional { $step }s follow this phase
log-extra-turn = { $player } will take an extra turn
log-extra-turn-after-next = { $player } will take an extra turn after their next turn

## Casting, playing and abilities.

# $id: the spell's object id ("#12").
log-casts = { $player } casts { $card } ({ $id })
log-casts-kicked = { $player } casts { $card } (kicked) ({ $id })
log-plays = { $player } plays { $card }
# $index: which of the source's abilities.
log-activates = { $player } activates ability { $index } of { $source }
log-chooses-mode = { $player } chooses mode { $mode }
# $source: what lets the player pay (a special action's source).
log-pays-for = { $player } pays { $cost } ({ $source })
log-mana-rider-triggers = { $card }'s mana was spent: its ability triggers
# $pool: the mana in the pool, as symbols.
log-adds-mana = { $player } adds mana, pool is now { $pool }
log-not-cast = { $card } isn't cast
log-not-played = { $card } isn't played
log-copy-not-cast = the copy of { $card } isn't cast
log-exiled-leaving-stack = { $card } is exiled instead of going to the graveyard

## Costs.

log-exiled-as-cost = { $card } is exiled as a cost
log-sacrificed-as-cost = { $card } is sacrificed as a cost
log-pays-life = { $player } pays { $amount } life
log-doesnt-pay = { $player } doesn't pay
log-blights = { $player } blights { $count } ({ $card })
log-beholds = { $player } beholds { $card }
log-beholds-for = { $player } beholds for { $card }
log-reveals-from-hand-for = { $player } reveals a card from their hand for { $card }
# $card: a card, or a creature type revealed.
log-reveals = { $player } reveals { $card }
log-splices = { $player } splices { $card } onto { $spell }
log-reveals-hand = { $player } reveals their hand
log-arranges-graveyard = { $player } reorders their graveyard
log-arranges-graveyard-at-random = { $player } reorders their graveyard at random
log-reveals-for = { $player } reveals { $card } ({ $source })
log-reveals-from-graveyard = { $player } reveals { $card } from their graveyard
log-reveals-from-outside = { $player } reveals { $card } from outside the game
log-puts-into-hand-from-outside = { $player } puts { $card } into their hand from outside the game
log-puts-companion-into-hand = { $player } puts their companion { $card } into their hand
log-puts-on-top-from-outside = { $player } puts { $card } on top of their library from outside the game
log-puts-into-library-from-outside = { $player } puts { $card } into their library from outside the game

## Triggered abilities and the stack.

# $text: the ability's rules text.
log-triggers-text = { $card } triggers: { $text }
log-triggers = { $card } triggers
log-triggers-additional = { $card } triggers an additional time
log-delayed-triggers = delayed ability of { $source } triggers
log-delayed-mana-ability-triggers = delayed ability of { $source } triggers (mana ability)
# $ability: the name of a player's inherent ability ("Speed").
log-player-ability-triggers = { $ability } ability of { $player } triggers
log-reflexive-triggers = reflexive ability of { $source } triggers
log-mana-ability-triggers = { $card } triggers (mana ability)
log-ability-removed-no-modes-chosen = ability of { $source } is removed: no modes chosen
log-ability-removed-no-mode-chosen = ability of { $source } is removed: no mode chosen
log-ability-removed-no-modes-left = ability of { $source } is removed: no modes left
log-ability-removed-no-targets = ability of { $source } is removed: no legal targets
log-ability-on-stack = ability of { $source } goes on the stack
log-resolves = { $card } resolves
log-ability-resolves = ability of { $source } resolves
# $card: a spell, or an ability (log-ability-of).
log-fizzles = { $card } doesn't resolve: all targets illegal
log-countered = { $card } is countered
log-x-becomes = X of { $item } becomes { $value }
log-cant-be-countered = { $card } can't be countered
log-retargeted = { $card } is retargeted
log-targets-cant-change = { $card }'s targets can't be changed
log-target-cant-change = { $card }'s target can't be changed
# $index: which target, from 0.
log-target-becomes = { $card }'s target { $index } becomes { $to }
log-copies = { $player } copies { $card }
log-put-on-stack-as-copy = { $player } puts { $card } back onto the stack
log-not-copied = { $card } isn't copied

## Combat.

# $action: "attack" or "block".
log-pays-to = { $player } pays { $mana } to { $action ->
    [attack] attack
   *[block] block
}
log-pays-cost-to = { $player } pays the cost to { $action ->
    [attack] attack
   *[block] block
}
log-attacks-with-nothing = { $player } attacks with nothing
# $attackers: a list of names.
log-attacks-with = { $player } attacks with { $attackers }
# Rule 702.22c. $creatures: a list of names.
log-attack-as-band = { $creatures } attack as a band
log-no-blockers = { $player } declares no blockers
# Rule 509.1d: the defending player won't pay the cost of the blocks another player chose.
log-refuses-cost-to-block = { $player } refuses to pay the cost to block
log-refuses-cost-to-attack = { $player } refuses to pay the cost to attack
# $blocks: a list of log-blocker.
log-blocks = { $player }: { $blocks }
log-blocker = { $blocker } blocks { $attacker }
log-stops-being-creature-in-combat = { $card } stops being a creature in combat
# $assignment: a list of log-assignment.
log-assigns = { $card } assigns { $assignment }
log-assignment = { $amount } to { $target }
# Rule 615.7. $parts: the damage of each source prevented, joined into a list.
log-shield-division = { $player } has the shield apply to { $parts }
log-shield-division-recipient-part = { $amount } of the damage to { $recipient }
log-shield-division-part = { $amount } of { $source }'s damage
log-optional-prevention = { $player } has { $card } prevent { $amount } of the damage { $source } would deal to { $recipient }
log-optional-prevention-declined = { $player } doesn't have { $card } prevent the damage { $source } would deal to { $recipient }
log-prevention-division = { $player } has { $card } prevent { $parts }
log-enters-attacking = { $card } enters attacking
log-is-attacking = { $card } is attacking
log-is-blocking = { $blocker } is blocking { $attacker }
log-removed-from-combat = { $card } is removed from combat
log-becomes-unblocked = { $card } becomes unblocked
log-effect-blocks = { $blocker } blocks { $attacker }
# Rule 702.22h: $attacker is in the band of a creature it blocks.
log-blocks-band-mate = { $blocker } also blocks { $attacker }, in the same band

## Damage and life.

log-lifelink = lifelink: { $card }
# $target: a player or an object.
log-deals-damage = { $source } deals { $amount } damage to { $target }
log-damage-redirected = damage to { $target } is dealt to { $to } instead
log-some-damage-redirected = { $amount } damage from { $source } to { $target } is dealt to { $to } instead
log-damage-cant-be-prevented = damage from { $source } to { $target } can't be prevented
log-damage-prevented = damage from { $source } to { $target } is prevented
log-some-damage-prevented = { $amount } damage from { $source } to { $target } is prevented
# $n: the damage added; $amount: the damage now.
log-damage-plus = { $source } deals that much damage plus { $n } instead ({ $amount })
log-damage-replaced = { $source } would deal { $amount } damage to { $target }; something else happens instead
log-damage-double = { $source } deals double that damage instead ({ $amount })
log-damage-triple = { $source } deals triple that damage instead ({ $amount })
log-damage-instead = { $source } deals { $amount } damage instead
# $counters: how many of which kind ("2 poison counters").
log-player-counters = { $player } gets { $counters }
# $life: the life total after.
log-gains-life = { $player } gains { $amount } life ({ $life })
log-loses-life = { $player } loses { $amount } life ({ $life })
log-life-gain-replaced = { $player }'s life gain of { $amount } is replaced
log-life-payment-replaced = { $player }'s payment of { $amount } life is replaced
log-loss-replaced = { $player }'s loss of the game is replaced
log-life-loss-replaced = { $player }'s loss of { $amount } life is replaced
log-life-total-becomes = { $player }'s life total becomes { $life }
# $life: the player's life total; $value: the creature's power or
# toughness.
log-exchanges-life = { $player } exchanges life total { $life } with { $card }'s { $value }
log-damage-removed = the damage on { $card } is removed

## Zones.

# $from, $to: zones; $id, $new_id: the object's ids before and after
# (rule 400.7).
log-moves = { $card } moves from { $from } to { $to } ({ $id } becomes { $new_id })
# To a player who doesn't know the card.
log-moves-hidden = a card moves from { $from } to { $to }
log-moves-too = { $card } moves from { $from } to { $to } ({ $id } becomes { $new_id } too)
log-draws = { $player } draws a card
log-learns = { $player } learns
log-draws-from-empty-library = { $player } tries to draw from an empty library
log-cant-draw-more = { $player } can't draw more than one card this turn
log-draw-replaced = { $player }'s draw is replaced
log-draws-replaced = { $player }'s instruction to draw { $count ->
    [one] a card
   *[other] { $count } cards
} is replaced
log-scry-replaced = { $player }'s scry { $count } is replaced
log-discards = { $player } discards { $card }
log-discards-onto-library = { $player } discards a card, putting it on top of their library
log-shuffles = { $player } shuffles
log-mills = { $player } mills { $count }
log-fateseals = { $player } fateseals { $owner }
log-scries = { $player } scries
log-surveils = { $player } surveils
log-looks-at = { $player } looks at { $count ->
    [one] { $count } card
   *[other] { $count } cards
}
log-revealed = { $card } is revealed
log-revealed-top-new-object = the revealed top card becomes a new object ({ $id })
log-chosen-at-random = { $card } is chosen at random
log-exiled-face-down = { $count ->
    [0] no cards are exiled face down
    [one] a card is exiled face down
   *[other] { $count } cards are exiled face down
}
log-face-down-pile-shuffled = a pile of { $count } face-down cards is shuffled
log-separates-piles = { $player } separates the cards into piles of { $first } and { $second }
log-chooses-pile = { $player } chooses a pile
# Rule 700.3: more than two piles.
log-separates-into-piles = { $player } separates the cards into { $count } piles
log-pile-chosen-at-random = One of { $player }'s piles is chosen at random
log-exiled-instead = { $card } is exiled instead
log-shuffled-instead = { $card } is shuffled into its owner's library instead
log-top-of-library-instead = { $card } is put on top of its owner's library instead
log-goes-on-top-instead = { $card } goes on top of its owner's library instead
log-bottom-of-library-instead = { $card } is put on the bottom of its owner's library instead
log-onto-battlefield-instead = { $card } is put onto the battlefield instead
log-discard-replaced = { $card } is discarded, and a replacement effect applies instead of putting it into the graveyard
log-copy-ceases-to-exist = the copy of { $card } ceases to exist
log-token-left-stays = { $card } is a token that has left the battlefield: it stays where it is
log-revealed-instead = { $card } is revealed
log-optional-replacement-applied = { $player } chooses to apply the replacement to { $card }
log-optional-replacement-declined = { $player } chooses not to apply the replacement to { $card }
log-orders-library-cards = { $player } orders the cards put into their library
log-orders-graveyard-cards = { $player } orders the cards put into their graveyard

## Permanents.

log-cant-enter = { $card } can't enter the battlefield
log-cant-enter-stays = { $card } can't enter the battlefield and stays where it is
log-cant-enchant-stays = { $card } can't enchant that and stays where it is
log-nothing-to-enchant-stays = { $card } has nothing to enchant and stays where it is
log-enters-unattached = { $card } enters unattached
log-enters-attached = { $card } enters attached to { $to }
log-attached-to = { $card } is attached to { $to }
log-becomes-unattached = { $card } becomes unattached
log-paired = { $card } is paired with { $with }
log-unpaired = { $card } and { $with } are no longer paired
log-enters-tapped = { $card } enters tapped
log-nothing-to-behold-tapped = { $card } has nothing to behold and enters tapped
log-nothing-to-reveal-tapped = { $card } has nothing to reveal and enters tapped
log-no-name-can-be-chosen = No name can be chosen for { $card }
# $copied: what it copies.
log-enters-as-copy = { $card } enters as a copy of { $copied }
log-becomes-copy = { $card } becomes a copy of { $copied }
# $chosen: the object chosen.
log-permanent-chooses = { $card } chooses { $chosen }
log-exiles-as-it-enters = { $card } exiles { $exiled } as it enters
log-protects = { $player } protects { $card }
log-now-protects = { $player } now protects { $card }
# $chosen: the player chosen.
log-chooses-friend = { $player } chooses { $chosen } as a friend
log-chooses-foe = { $player } chooses { $chosen } as a foe
log-chooses-player-for = { $player } chooses { $chosen } for { $card }
log-chooses-number-for = { $player } chooses { $number } for { $card }
log-chooses-direction-for = { $player } chooses { $direction ->
    [left] left
   *[right] right
} for { $card }
log-chooses-parity-for = { $player } chooses { $parity ->
    [even] even
   *[odd] odd
} for { $card }
# $word: one of the two words the card offers ("war", "peace").
log-chooses-word-for = { $player } chooses { $word } for { $card }
# $option: which of the permanent's options it becomes.
log-becomes-option = { $card } becomes option { $option }
# $what: what kind of thing was chosen.
log-chooses-for = { $player } chooses { $what ->
    [creature-type] a creature type
    [card-type] a card type
    [basic-land-type] a basic land type
    [land-type] a land type
    [planeswalker-type] a planeswalker type
    [color] a color
    [card-name] a card name
    [nonland-card-name] a nonland card name
    [land-card-name] a land card name
    [creature-card-name] a creature card name
    [artifact-card-name] an artifact card name
    [nonbasic-land-card-name] a nonbasic land card name
    [not-basic-land-card-name] a card name other than a basic land card name
    [nonartifact-nonland-card-name] a nonartifact, nonland card name
    [noncreature-nonland-card-name] a noncreature, nonland card name
   *[mode] a mode
} for { $card }
log-enters-under-control = { $card } enters under { $player }'s control instead
log-exiled-instead-of-entering = { $card } is exiled instead of entering
log-token-nothing-to-enchant = { $card } has nothing it can enchant, so the token isn't created
# $token: the token's name; $id: its object id.
log-creates-token = { $player } creates { AN($token) } token ({ $id })
log-gets-emblem = { $player } gets an emblem ({ $id })
log-indestructible-survives = { $card } is indestructible and survives
log-destroyed = { $card } is destroyed
log-shield-counter-removed = { $card } isn't destroyed: a shield counter is removed instead
log-not-destroyed-effect-instead = { $card } isn't destroyed: { $source }'s effect happens instead
log-not-countered-effect-instead = { $card } isn't countered: { $source }'s effect happens instead
log-regenerates = { $card } regenerates
log-cant-be-exiled = { $card } can't be exiled
log-cant-be-sacrificed = { $card } can't be sacrificed
log-sacrifices = { $player } sacrifices { $card }
log-sacrificed-sba = { $card } is sacrificed (state-based action)
log-put-into-graveyard = { $card } is put into its owner's graveyard
log-put-into-graveyard-unattached = { $card } is put into its owner's graveyard (not legally attached)
log-legend-rule = legend rule: { $card } is put into the graveyard
log-turned-face-up = { $card } is turned face up
log-cant-have-counters = { $card } can't have counters put on it
log-gets-counters = { $card } gets { $counters }
log-counters-moved = { $counters } moved from { $from } to { $to }
log-counters-removed = { $counters } removed from { $card }
# $change: the change to power and toughness ("+2/+2").
log-pump = { $card } gets { $change } until end of turn
log-gains-control = { $player } gains control of { $card }
log-becomes-level = { $card } becomes level { $level }
log-becomes-suspected = { $card } becomes suspected
log-no-longer-goaded = { $card } is no longer goaded
log-no-longer-suspected = { $card } is no longer suspected
log-becomes-harnessed = { $card } becomes harnessed
log-becomes-renowned = { $card } becomes renowned
log-ceases-to-be-bestowed = { $card } is no longer bestowed
log-ceases-to-be-mutating = { $card } is no longer mutating
log-mutates-over = { $player } mutates { $card } over { $creature }
log-mutates-under = { $player } mutates { $card } under { $creature }
log-becomes-monstrous = { $card } becomes monstrous
log-becomes-solved = { $card } becomes solved
log-becomes-saddled = { $card } becomes saddled
log-explores = { $card } explores: { $revealed } is revealed
# Rule 701.30c. $mana_value: the revealed card's mana value.
log-clash-reveals = { $player } reveals { $card } (mana value { $mana_value }) for the clash
log-clash-bottom = { $player } puts { $card } on the bottom of their library
log-clash-won = { $player } wins the clash
log-clash-no-winner = Nobody wins the clash

## Choices.

# $choice: what was chosen (a type, a name, a number, a color, colors).
log-chooses = { $player } chooses { $choice }
log-number-chosen-at-random = { $choice } is chosen at random
log-secretly-chooses-creature-type = { $player } secretly chooses a creature type
log-secretly-chooses-player = { $player } secretly chooses an opponent
# $chosen is the player $player chose secretly.
log-reveals-chosen-player = { $player } reveals the player they chose: { $chosen }
log-secretly-chooses-number = { $player } secretly chooses a number
log-reveals-number = { $player } reveals the number { $number }
log-guesses-number = { $player } guesses the number is { $number }
# $life: how much life the bid is.
log-bids-life = { $player } bids { $life } life
log-lets-bid-stand = { $player } lets the bid of { $life } life stand
# $from, $to: the words a text-changing effect replaces.
log-text-changed = text changed: { $from } becomes { $to }
log-exchanges-text-boxes = { $first } and { $second } exchange text boxes
log-applies-replacement = { $player } applies the replacement effect of { $source }
log-declines-replacement = { $player } doesn't apply the replacement effect of { $source }
log-gives-gift = { $player } gives a gift
log-assists = { $player } pays { $mana } toward { $card }
log-exiles-opening-hand = { $player } exiles their hand with { $card } and draws that many cards
log-coins-flipped-to-keep-one = { $player } flips { $count } coins to keep one: { $heads } heads
log-coins-were-for = Those coins were for { $object }
log-coins-flipped = { $count } coins flipped: { $heads } heads
log-die-rolled = { $player } rolls { $natural } on a d{ $sides } (result { $result })
log-die-roll-ignored = { $player } ignores a roll of { $natural }
log-die-result-changed = { $player } makes a result of { $from } { AN($to) } ({ $card })
log-die-result-exchanged = { $player } exchanges a result of { $from } for { $to } ({ $card })
log-assigned-to-sector = { $card } is in the { $sector ->
        [alpha] alpha
        [beta] beta
       *[gamma] gamma
    } sector
log-ventures-into-room = { $player } ventures into { $room } ({ $card })
log-completes-dungeon = { $player } completes { $card }
log-cant-venture = { $player } can't venture into the dungeon again this turn
log-flips-heads = { $player }'s coin comes up heads
log-flips-tails = { $player }'s coin comes up tails
log-wins-flip = { $player } wins the coin flip
# $count: the coins flipped; $won: how many of the flips the player won.
log-wins-flips = { $player } wins { $won } of { $count } coin flips
log-loses-flip = { $player } loses the coin flip

## Replacement effects (rule 616.1): the order the engine applied them
## in, and what GameState::replacement_choices shows.

# $effect: the effect applied first (replacement-label-*, or its source,
# log-effect-source); $others: a list of the others.
log-replacement-first-chosen = { $player } applies the effect of { $effect } first (as chosen; also applicable: { $others })
log-replacement-first-default = { $player } applies the effect of { $effect } first (default: earliest timestamp; also applicable: { $others })
# A replacement effect of a permanent's ability, named by the permanent.
log-effect-source = { $card }
replacement-label-redirection-effect = a redirection effect
replacement-label-doubling-effect = a damage-doubling effect
replacement-label-prevention-shield = a prevention shield
replacement-label-regeneration-shield = a regeneration shield
replacement-label-shield-counter = { $card }'s shield counter
replacement-label-stun-counter = { $card }'s stun counter
replacement-label-protection = { $card }'s protection
replacement-label-loyalty = { $card }'s loyalty
# $counter: a kind of counter (counter-*).
replacement-label-intrinsic-counters = { $card }'s { $counter } counters
replacement-label-played-enters-tapped = "each land played this way enters tapped"
replacement-label-finality-counter = finality counter
# $cost: the costs of one of the card's madness abilities.
replacement-label-madness = madness { $cost }
replacement-label-enters-under-control = "enters under { $player }'s control instead"

# The event replacement effects would modify, as a choice of their order
# shows it.
replacement-event-damage = { $amount } damage from { $source } to { $target }
replacement-event-gain-life = { $player } gains { $amount } life
replacement-event-pay-life = { $player } pays { $amount } life
replacement-event-lose-game = { $player } loses the game
replacement-event-lose-life = { $player } loses { $amount } life
replacement-event-put-into-graveyard = { $card } would be put into a graveyard
replacement-event-enters = { $card } enters the battlefield
replacement-event-would-enter = { $card } would enter the battlefield
replacement-event-destroyed = { $card } would be destroyed
replacement-event-untap = { $card } would untap
replacement-event-countered = { $card } would be countered
replacement-event-discarded = { $card } is discarded
replacement-event-draw = { $player } draws a card
replacement-event-draws = { $player } draws { $count } cards
replacement-event-learn = { $player } learns
# $counter: a kind of counter (counter-*); $target: a player or object.
replacement-event-counters = { $count } { $counter } { $count ->
    [one] counter
   *[other] counters
} put on { $target }
# $tokens: a list of replacement-token-count.
replacement-event-tokens = { $player } creates { $tokens } tokens
replacement-token-count = { $count } { $token }
replacement-event-tapped-for-mana = { $card } is tapped for mana
replacement-event-adds-mana = { $card } adds mana
replacement-event-mill = { $player } mills { $count }
replacement-event-proliferate = { $player } proliferates { $count ->
    [one] { $count } time
   *[other] { $count } times
}
replacement-event-copy-spell = { $player } copies { $card } { $count ->
    [one] { $count } time
   *[other] { $count } times
}
replacement-event-scry = { $player } scries { $count }
replacement-event-villainous-choice = { $player } faces a villainous choice { $count ->
    [one] { $count } time
   *[other] { $count } times
}
replacement-event-lose-unspent-mana = { $player } loses unspent mana
# A keyword action a replacement effect modifies: $action is "explores"
# or "connives".
replacement-event-keyword-action = { $card } { $action ->
    [explores] explores
   *[connives] connives
}
