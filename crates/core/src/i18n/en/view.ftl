# The board and the stack as a client shows them (queries::board_view,
# card_summary, stack_view): names, keywords, choices made, counters.

# A player named by their name (no reader, or more than two players):
# $name is the name, as the player gave it.
view-player-name = { $name }

## A permanent's designations (each a marker effects can identify).

view-designation-solved = solved
view-designation-suspected = suspected
view-designation-sector = in the { $sector ->
        [alpha] alpha
        [beta] beta
       *[gamma] gamma
    } sector
view-designation-renowned = renowned
view-designation-monstrous = monstrous
view-designation-ring-bearer = Ring-bearer
view-designation-harnessed = harnessed
view-designation-saddled = saddled
view-designation-prepared = prepared

## What a permanent is or has that its card doesn't show, beside the names of
## the types, colors and keywords it has gained.

view-gained-not-legendary = not legendary
view-gained-every-creature-type = every creature type
view-gained-no-abilities = no abilities

## Choices made for a permanent (rules 614.12a, 607.2d).

# $kind is the creature type; $secretly is "yes" when it was chosen in
# secret (rule 607.2d).
view-chosen-creature-type = { $secretly ->
    [yes] chosen creature type: { $kind }, chosen secretly
   *[no] chosen creature type: { $kind }
}
# A secret choice the state doesn't show (GameState::view_for hides it).
view-chosen-creature-type-hidden = a creature type chosen secretly
# $kind is a land type or a planeswalker type.
view-chosen-type = chosen type: { $kind }
# $color is a color's name ("red").
view-chosen-color = chosen color: { $color }
# $name is a card name.
view-chosen-name = chosen name: { $name }
# $kind is a card type's name ("creature").
view-chosen-card-type = chosen card type: { $kind }
# $abilities: the abilities chosen ("first strike and lifelink").
view-chosen-abilities = chosen abilities: { $abilities }
# $word is an anchor word ("Khans").
view-chosen-anchor-word = chosen: { $word }
# $colors: the colors circled on the card ("white and blue").
view-circled-colors = circled colors: { $colors }
# $kinds are the creature types noted for it ("Elf and Druid").
view-noted-creature-types = noted creature types: { $kinds }
# $results are the results of dice stored on it ("1, 1, 4").
view-stored-results = stored results: { $results }
view-chosen-number = chosen number: { $number }
view-chosen-direction = chosen direction: { $direction ->
    [left] left
   *[right] right
}
# $player is a player in words ("you", "your opponent", a name).
view-chosen-player = chosen player: { $player }
# $player as above; $word is one of the two the card offers ("war", "peace").
view-chosen-word = { $player } chose { $word }
# A secret choice the state doesn't show (GameState::view_for hides it).
view-chosen-player-hidden = a player chosen secretly

## Battles and attacks.

# Rules 310.9 / 310.9e: $player is a player in words.
view-protected-by = protected by { $player }
# Rules 506.3 / 508.1b: $name is the attacked permanent's name.
view-attacks = attacks { $name }
# Rule 702.22c: a badge on each creature of an attacking band; $number tells apart several bands.
view-band = band
view-band-number = band { $number }
# $creatures: the names of the others in its band.
view-in-a-band = in a band with { $creatures }

## Face-down permanents and spells (rule 708.2a).

# What a face-down permanent is: $power and $toughness are numbers,
# $artifact is "yes" for an artifact creature, $how is how it came to be
# face down (a view-face-down-how-* message).
view-face-down = { $artifact ->
    [yes] a face-down { $power }/{ $toughness } artifact creature, { $how }
   *[no] a face-down { $power }/{ $toughness } creature, { $how }
}
# The same with ward (rules 702.168b, 701.58a); $cost is the ward cost
# ("{2}").
view-face-down-ward = { $artifact ->
    [yes] a face-down { $power }/{ $toughness } artifact creature with ward { $cost }, { $how }
   *[no] a face-down { $power }/{ $toughness } creature with ward { $cost }, { $how }
}
# The same with a creature type the effect lists (rule 708.2).
view-face-down-subtype = { $artifact ->
    [yes] a face-down { $power }/{ $toughness } { $kind } artifact creature, { $how }
   *[no] a face-down { $power }/{ $toughness } { $kind } creature, { $how }
}
view-face-down-how-morph = morph
view-face-down-how-disguise = disguise
view-face-down-how-manifest = manifested
view-face-down-how-cloak = cloaked
view-face-down-how-stated = with stated characteristics
# A face-down permanent that is a land; $land is its basic land type.
view-face-down-land-type = a face-down { $land } land
# A face-down card whose kind isn't known.
view-face-down-card = a face-down card
# The name of a face-down object (rule 708.2a: it has none).
view-face-down-creature = a face-down creature
view-face-down-land = a face-down land
view-face-down-spell = a face-down spell

## Effects on a permanent that end this turn (rule 514.2).

# P/T changes summed: $power and $toughness are signed numbers ("+2",
# "-1"), already written.
view-temporary-pt = { $power }/{ $toughness }
view-temporary-exile-instead-of-dying = exiled if it would die
view-temporary-exile-instead-of-graveyard = exiled if it would go to a graveyard
view-temporary-library-bottom-instead-of-graveyard = put on the bottom of its library if it would go to a graveyard
view-temporary-prevent-combat-damage-to = combat damage to it is prevented
view-temporary-prevent-next-damage = the next { $count } damage to it is prevented
view-temporary-control-changed = control changed
view-temporary-characteristics = characteristics changed
view-temporary-switched = power and toughness switched
view-temporary-rules-text = has another permanent's rules text
view-temporary-regeneration-shield = regeneration shield
# A text-changing effect (rule 612.1): $from and $to are a color or
# subtype word.
view-temporary-text-changed = text changed: { $from } to { $to }
view-temporary-prevention-shield = damage from a source is prevented
view-temporary-prevent-combat-damage-dealt = combat damage it would deal is prevented
view-temporary-prevent-damage-dealt = damage it would deal is prevented
view-temporary-damage-cant-be-prevented = its damage can't be prevented
view-temporary-damage-to-it-fixed = damage to it can't be prevented or redirected
view-temporary-damage-from-it-fixed = its damage can't be prevented or redirected
view-temporary-copy = a copy until end of turn
view-temporary-exile-as-it-resolves = exiled as it resolves
view-temporary-exile-instead-of-leaving = exiled if it would leave the battlefield
view-temporary-additional-loyalty-activation = one more loyalty ability may be activated this turn
view-temporary-loyalty-activations = loyalty abilities may be activated { $count } times this turn

## Restrictions on a permanent this turn (rules 508.1, 509.1).

view-restriction-cant-block = can't block
view-restriction-cant-attack-or-block = can't attack or block
view-restriction-cant-be-blocked = can't be blocked
# $what is a filter in the plural ("creatures with flying").
view-restriction-cant-be-blocked-by = can't be blocked by { $what }
view-restriction-attacks-each-combat = attacks each combat if able
view-restriction-all-able-to-block = all creatures able to block it do so
view-restriction-block-additional = can block { $count ->
    [one] an additional creature
   *[other] an additional { $count } creatures
} each combat
view-restriction-doesnt-untap = doesn't untap during its controller's untap step
view-restriction-must-be-blocked = must be blocked if able
view-restriction-max-attackers = { $count ->
    [one] no more than one creature can attack it each combat
   *[other] no more than { $count } creatures can attack it each combat
}
view-restriction-cant-attack = can't attack
# $who is a player in words, or a view-who-* message.
view-restriction-cant-attack-player = can't attack { $who }
view-restriction-cant-attack-player-or-planeswalkers = can't attack { $who } or planeswalkers they control
view-restriction-attacks-player = attacks { $who } if able
view-restriction-cant-attack-battles = can't attack battles
view-restriction-attacks-this-turn = attacks this turn if able
view-restriction-attacks-player-this-turn = attacks { $who } this turn if able
view-restriction-attacks-only-in-chosen-direction = can attack only the nearest opponent in the chosen direction and planeswalkers they control
view-restriction-cant-attack-player-condition = can't attack a player who doesn't meet a condition
view-restriction-max-blockers = { $count ->
    [one] can't be blocked by more than one creature
   *[other] can't be blocked by more than { $count } creatures
}
# $what is a filter in the plural.
view-restriction-cant-attack-permanent = can't attack { $what }
view-restriction-cant-block-creatures = can't block { $what }
view-restriction-cant-become-untapped = can't become untapped
view-restriction-cant-phase-out = can't phase out
view-restriction-cant-crew = can't crew Vehicles
view-restriction-cant-saddle = can't saddle Mounts
view-restriction-cant-tap-for-teamwork = can't be tapped for teamwork
view-restriction-cant-tap-for-station = can't station
view-restriction-cant-be-sacrificed = can't be sacrificed
view-restriction-cant-be-beamed-up = can't be beamed up
# $count is how many other creatures must attack (block); $what is a
# filter for one of them.
view-restriction-cant-attack-unless-others = { $count ->
    [one] can't attack unless another { $what } attacks
   *[other] can't attack unless { $count } other creatures attack
}
view-restriction-cant-block-unless-others = { $count ->
    [one] can't block unless another { $what } blocks
   *[other] can't block unless { $count } other creatures block
}
view-restriction-attacks-only-alone = can only attack alone
view-restriction-min-blockers = can't be blocked except by { $count } or more creatures
view-restriction-all-must-block = can't be blocked unless all creatures defending player controls block it
view-restriction-blocks-if-able = blocks if able
view-restriction-blocks-each-attacker = blocks each attacking creature if able
view-restriction-must-block = must block a creature this turn
view-restriction-lethal-damage-only-from-one-source = destroyed only by lethal damage from a single source
view-restriction-cant-be-regenerated = can't be regenerated
view-restriction-assigns-no-combat-damage = assigns no combat damage
view-restriction-abilities-cant-be-activated = its activated abilities can't be activated
view-restriction-block-any-number = can block any number of creatures
view-restriction-block-as-though-reach = can block { $what } as though it had reach
view-restriction-block-as-though-no-shadow = can block creatures with shadow as though they didn't have shadow
view-restriction-block-as-though-no-landwalk = can block creatures with landwalk abilities as though they didn't have those abilities
view-restriction-block-as-though-without = can block creatures with { $keyword } as though they didn't have { $keyword }
# $what is a filter with its article ("an Island").
view-restriction-cant-attack-unless-defender-controls = can't attack unless defending player controls { $what }
view-restriction-attacks-planeswalker = attacks { $what } if able
view-restriction-cant-attack-unless-defender-poisoned = can't attack unless defending player is poisoned
view-restriction-cant-attack-unless-defender-condition = can't attack unless a condition on the defending player is met
view-restriction-attacks-if-any-attacks = attacks if able if { $what } attacks
view-restriction-cant-be-turned-face-up = can't be turned face up
view-restriction-goaded = goaded by { $who }
view-restriction-cant-become-suspected = can't become suspected
view-restriction-cant-be-equipped = can't be equipped
view-restriction-cant-transform = can't transform
view-restriction-must-be-blocked-by-at-least = must be blocked by { $count } or more creatures if able
view-restriction-must-be-blocked-by = must be blocked by { $blockers } if able

# Who a restriction names, when it's no one player.
view-who-any = any player
view-who-chosen = a chosen player
view-who-enchanted-player = the enchanted player
# $player is a player in words.
view-who-opponent-of = an opponent of { $player }

## The stack (queries::stack_view).

# A spell on the stack: $name is its card name.
view-stack-spell = { $name }
# A copy of a spell (rule 707.10).
view-stack-spell-copy = Copy of { $name }
# An activated or triggered ability on the stack: $source is its source's
# name.
view-stack-activated = Ability of { $source }
view-stack-triggered = Triggered ability of { $source }
# An ability with no source (rule 702.179d: a player's speed ability).
view-stack-ability = Ability

# Rule 701.66a: what earthbending makes, on a card that doesn't spell it out.
printed-earthbend-return = When it dies or is exiled, return it to the battlefield tapped.
