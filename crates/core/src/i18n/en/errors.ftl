# Why an action is refused (InvalidAction and its reasons).
#
# $player, $expected: a player as the engine names it ("P1"). $object: an
# object id ("#12"). $card, $source: an object's name, or a face-down object's words (errors-face-down-*).
# $reason: another message of this file, the reason in words.

## The refusals (crates/core/src/error.rs).

errors-game-over = the game is over
errors-no-such-player = no player { $player }
errors-player-not-in-game = { $player } is no longer in the game
errors-no-priority = { $player } does not have priority
# $decision: the pending decision in words (decision-named-*).
errors-decision-pending = a decision is pending: { $decision }
errors-no-decision-pending = no decision of that kind is pending
errors-wrong-player = { $player } is not the player expected to act ({ $expected })
errors-no-such-object = no object { $object }
errors-wrong-zone = { $object } is not in the required zone
errors-not-controller = { $player } does not control { $object }
errors-not-a-land = { $object } is not a land
errors-cannot-cast-land = { $object } is a land; lands are played, not cast
errors-land-limit-reached = already played a land this turn
errors-sorcery-timing = only allowed during your main phase when the stack is empty
errors-cannot-pay-cost = cannot pay the cost: { $reason }
errors-unexpected-x = x is { $x } but the cost has no X
errors-wrong-target-count = expected { $expected ->
    [one] 1 target
   *[other] { $expected } targets
}, got { $got }
# $number: the target's position, from 1. $target: an object id, a player, or
# "no target" (target-none).
errors-illegal-target = target { $number } ({ $target }) is illegal
errors-no-such-activated-ability = { $object } has no activated ability at index { $index }
errors-already-tapped = { $object } is already tapped
errors-summoning-sick = { $object } has summoning sickness
errors-illegal-attacker = { $object } can't attack: { $reason }
# $reason: errors-attack-requirements, errors-block-requirements.
errors-creature-required = { $object }: { $reason }
errors-illegal-blocker = { $object } can't block: { $reason }
errors-invalid-choice = invalid choice: { $reason }
# $choice: the replacement-order choice's number.
errors-invalid-replacement-order = invalid replacement order for choice { $choice }: { $reason }
errors-loyalty-already-activated = a loyalty ability of { $object } was already activated this turn
errors-not-enough-loyalty = { $object } doesn't have enough loyalty
errors-missing-cards = the game doesn't have the { $count ->
    [one] definition
   *[other] definitions
} of { $cards }: add { $count ->
    [one] it
   *[other] them
} to the game's cards and try again

## A face-down object as a reason names it (rule 708.2).

errors-face-down-spell = a face-down spell
errors-face-down-creature = a face-down creature
errors-face-down-land = a face-down land
errors-face-down-card = a face-down card

## Paying mana (mana.rs).

# $kind: a mana type in words (color-*).
errors-mana-short-of-type = need { $needed } more { $kind } mana
errors-mana-short-generic = need { $needed } more mana for the generic part of the cost
errors-mana-short-snow = need { $needed } more mana from snow sources
errors-mana-short-x = need { $needed } more mana that can be spent on X
# $symbols: hybrid mana symbols ("{R/W}{C/U}").
errors-mana-short-hybrid = need more mana for { $symbols }
# $position: a mana unit's position in the pool, from 0.
errors-mana-no-such-unit = there is no mana at pool position { $position } (or it was chosen twice)
errors-mana-unusable = the mana at pool position { $position } can't be spent on this
errors-mana-wrong-amount = { $chosen } mana chosen for a cost of { $needed }
# $shortfall: errors-mana-short-*.
errors-mana-chosen-short = the chosen mana can't pay the cost: { $shortfall }

## Keyword abilities and actions (mechanics/).

errors-no-blitz = { $card } has no blitz
errors-no-dash = { $card } has no dash
errors-no-casualty = the spell has no casualty
errors-casualty-too-many = at most { $count } casualty { $count ->
    [one] cost
   *[other] costs
} (one creature each)
errors-casualty-twice = a creature can be sacrificed only once
errors-casualty-not-creature = casualty: sacrifice a creature you control
errors-casualty-power = casualty { $n }: sacrifice a creature you control with power { $n } or greater
errors-collect-evidence-card = { $object } can't be exiled to collect evidence
errors-collect-evidence-total = collect evidence { $n }: the exiled cards' total mana value is only { $total }
errors-no-conspire = the spell has no conspire
errors-conspire-once = each instance of conspire is paid once
errors-conspire-creatures = conspire: tap two untapped creatures you control that share a color with it
# $keyword: "crew" or "saddle" (rules 702.122a / 702.171a), a selector.
errors-crew-creature = { $keyword ->
    [saddle] { $object } can't saddle it
   *[crew] { $object } can't crew it
}
errors-crew-power = { $keyword ->
    [saddle] saddle { $n } needs total power { $n }
   *[crew] crew { $n } needs total power { $n }
}
errors-sacrifice-this-way = { $object } can't be sacrificed this way (or is chosen twice)
errors-no-back-face = { $card } has no back face to cast
errors-no-back-face-to-play = { $card } has no back face to play as a land
errors-cant-cast-transformed = { $card } can't be cast transformed
errors-enlist-not-attacking = enlist: only a creature chosen to attack enlists
errors-enlist-instances = enlist: one creature for each instance of enlist (rule 702.154d)
errors-enlist-twice = enlist: a creature can be tapped only once
errors-band-not-attacking = band: only creatures chosen to attack can be in a band
errors-band-twice = band: a creature can be in only one band
errors-band-target = band: every creature in a band attacks the same player, planeswalker or battle
errors-band-illegal = band: these creatures can't attack as a band
errors-exert-not-attacking = exert: only a creature declared as an attacker can be exerted as it attacks
errors-exert-twice = exert: a creature can be exerted only once as it attacks
errors-exert-cant = exert: this creature can't be exerted as it attacks
errors-enlist-attacker = enlist: it can't tap a creature chosen to attack
errors-enlist-creature = enlist: tap an untapped nonattacking creature you control, other than it, with haste or that you've controlled since the turn began
errors-enlist-tapped = enlist: the creature to tap is already tapped
errors-no-alternative-ability-cost = nothing lets this ability's cost be paid another way now
errors-no-evoke = this card has no evoke
errors-no-mana-cost = { $card } has no mana cost, which can't be paid
errors-cost-names-the-spell = { $card } is on the stack while its costs are paid, so it can't pay them
errors-gone-for-mana = { $card } has already been given up for mana, so it can't pay for this
errors-cant-cast-face-down = { $card } can't be cast face down that way
errors-no-morph-cost = it has no morph cost
errors-no-disguise-cost = it has no disguise cost
errors-face-up-not-for-mana-cost = it can't be turned face up for its mana cost
errors-face-up-which-cost = turn it face up for its morph or disguise cost, or its mana cost
errors-not-face-down = not a face-down permanent
errors-not-your-permanent = you don't control that permanent
errors-cant-turn-face-up = it can't be turned face up
errors-cost-has-no-x = that cost has no X
errors-face-up-only-cost = turning a permanent face up takes only its cost
errors-flashback-instant-sorcery = flashback casts only instant and sorcery spells
errors-no-flashback = { $card } has no flashback
errors-forage-name = forage: name three cards in your graveyard or a Food you control
errors-forage-food = forage: sacrifice a Food you control
errors-forage-exile = forage: exile three cards from your graveyard
errors-no-foretell = { $card } has no foretell ability
errors-foretell-turn = a card can be foretold only during its owner's turn
errors-foretell-only-cost = foretelling takes only {"{"}2{"}"}
errors-no-foretell-cost = { $card } has no foretell cost
errors-no-gift = this spell has no gift
errors-gift-opponent = a gift is promised to an opponent
errors-gift-one-opponent = a gift is promised to one opponent
errors-no-assist = this spell doesn't have assist
errors-assist-another-player = assist asks one other player
errors-assist-no-generic = there is no generic mana in the cost to help with
errors-assist-mana-later = with assist, pay your mana after the other player has
errors-assist-only-mana = only mana can pay this
errors-assist-amount = pay from 1 to { $max } mana, or decline
errors-no-harmonize = { $card } has no harmonize
errors-no-freerunning = this spell has no freerunning
errors-freerunning-condition = no Assassin you controlled has dealt combat damage to a player this turn
errors-no-escape = { $card } has no escape
errors-no-beam-me-up = { $card } has no beam me up
errors-beam-me-up-instant-sorcery = beam me up casts only instant and sorcery spells
errors-no-disturb = { $card } has no disturb to cast it transformed
errors-no-more-than-meets-the-eye = { $card } has no More Than Meets the Eye to cast it converted
errors-no-cleave = { $card } has no cleave cost
errors-cant-fuse = { $card } can only be cast fused from its owner's hand, as a split card with fuse
errors-no-overload = { $card } has no overload cost
errors-harmonize-not-paid = a creature is tapped for harmonize only when its harmonize cost is paid
errors-harmonize-mana = the creature tapped for harmonize can't also be tapped for mana
errors-harmonize-creature = harmonize taps an untapped creature you control
errors-harmonize-one = harmonize taps up to one creature
errors-no-emerge = this spell has no emerge
errors-emerge-not-paid = a permanent is sacrificed for emerge only when its emerge cost is paid
errors-emerge-sacrifice = emerge sacrifices a creature you control
errors-emerge-one = emerge sacrifices exactly one creature
errors-no-impending = this card has no impending
errors-no-bestow = this card has no bestow ability
errors-no-mutate = this card has no mutate ability
errors-no-inset-spell = { $card } has no Adventure or Omen
errors-no-such-kicker = { $card } has no such kicker
errors-kicker-once = kicker can be paid once
errors-no-mayhem = { $card } has no mayhem cost
errors-shield-division-total = choose sources { $amount } times in all, once for each 1 damage prevented
errors-shield-division-source = choose only sources of the damage
errors-shield-division-too-much = a source is chosen more times than the damage it deals
errors-shield-recipients-total = choose players and permanents { $amount } times in all, once for each 1 damage
errors-shield-recipients-recipient = choose only players and permanents the damage would be dealt to
errors-shield-recipients-too-much = a player or permanent is chosen more times than the damage dealt to it
errors-not-keyword-alternative-cost = not a keyword's alternative cost
errors-alternative-cost-offered = that alternative cost can be paid only as the effect offering it resolves
errors-cast-only-for-named-cost = the effect lets it be cast only for the cost it names
# $what: errors-return-sneak, errors-return-web-slinging or errors-return-beam-me-up.
errors-return-to-hand = return { $what } to its owner's hand
errors-return-sneak = an unblocked attacker you control
errors-return-web-slinging = a tapped creature you control
errors-return-beam-me-up = a creature you control that can be beamed up
errors-no-such-offspring = { $card } has no such offspring ability
errors-offspring-once = an offspring cost can be paid once
errors-no-buyback = this spell has no buyback cost
errors-only-chosen-color = Only mana of the chosen color can pay for this ability
errors-x-colors = X can't be paid with mana of those colors
errors-splice-once = each card can be spliced onto a spell only once
errors-cant-splice = { $card } can't be spliced onto this spell
errors-offering-one = offering sacrifices one permanent
errors-offering-sacrifice = that permanent can't be sacrificed for this spell's offering
errors-no-mana-player-choice = That mana ability can't add mana for that player
errors-no-mana-object-choice = That mana ability can't choose those
errors-no-such-replicate = { $card } has no such replicate cost
errors-no-such-repeatable-cost = { $card } has no such additional cost
errors-repeatable-cost-once = each additional cost is named once (pay it more times with its count)
errors-replicate-once = each replicate cost is named once (pay it more times with its count)
errors-no-plot = { $card } has no plot ability
errors-plot-abilities = { $card } has { $count } plot { $count ->
    [one] ability
   *[other] abilities
}
errors-plot-only-mana = plotting takes only mana (and life for Phyrexian symbols)
errors-no-suspend = { $card } has no suspend ability
errors-suspend-only-mana = suspending takes only mana (and life for Phyrexian symbols)
errors-suspend-x-zero = X can't be 0 for suspend
errors-no-prototype = { $card } has no prototype
errors-not-split-card = { $card } isn't a split card
errors-choose-half = choose which half to cast (rule 709.3)
errors-not-room = not a Room permanent
errors-unlock-timing = a door is unlocked only in a main phase of your turn with an empty stack (rule 116.2m)
errors-no-companion = you have no companion outside the game (rule 702.139a)
errors-no-card-outside-game = you have no such card outside the game (rule 400.11b)
errors-companion-timing = a companion is put into your hand only when you could cast a sorcery (rule 116.2g)
errors-companion-only-cost = putting a companion into your hand costs {3} and nothing else
errors-not-locked-door = not a locked door of a Room you control
errors-unlock-only-cost = unlocking a door takes only its unlock cost
errors-sneak-timing = sneak can be used only during your declare blockers step
errors-no-such-sneak = this spell has no such sneak ability
errors-teamwork-once = a teamwork cost is paid once
errors-no-teamwork = the spell has no teamwork
errors-teamwork-creature = { $object } can't be tapped for teamwork
errors-teamwork-power = teamwork { $n } needs creatures with total power { $n }
errors-no-warp = { $card } has no warp
errors-no-web-slinging = this spell has no web-slinging

## Modes (rule 700.2).

errors-not-modal = not a modal spell
errors-modes-in-order = give the chosen modes in the order written
errors-no-such-mode = no such mode
errors-mode-twice = the same mode can't be chosen twice
errors-pawprint-budget = choose up to { $budget } {"{"}P{"}"} worth of modes
errors-choose-one-mode = choose one mode with `mode`
errors-choose-n-modes = choose { $n ->
    [one] one mode
   *[other] { $n } modes
}
errors-choose-modes-range = choose { $min } to { $max } modes
errors-choose-modes-with-modes = choose its modes with `modes`
errors-choose-several-modes = choose several modes (`modes`)
errors-choose-a-mode = choose a mode

## The game's start (rule 103).

errors-begin-on-battlefield = { $object } can't begin the game on the battlefield
errors-not-a-mulligan-choice = choose one card in your hand that can be used instead of deciding whether to mulligan
errors-no-more-mulligans = no more mulligans: the opening hand would be zero cards

## Replacement order (rule 616.1e).

errors-replacement-order-twice = the choice is given an order twice
errors-no-replacement-choice = the action made no such replacement-order choice
errors-replacement-order-permutation = the order must list each of the choice's effects once

## Choices.

errors-choose-exactly-one-candidate = choose exactly one of the candidates
errors-choose-exactly = choose exactly { $count } different candidates

## Tapping or exiling to pay (convoke 702.51, improvise 702.126, delve 702.66, waterbend 701.67).

errors-tap-pay-once = each object can pay only once
# $way: "improvise", "waterbend", "convoke" or "delve", a selector.
errors-tap-pay-too-many = { $way ->
    [improvise] more permanents named for improvise than generic mana they can pay for
    [delve] more permanents named for delve than generic mana they can pay for
    [convoke] more permanents named for convoke than generic mana they can pay for
   *[waterbend] more permanents named for waterbend than generic mana they can pay for
}
errors-cant-tap-for = { $way ->
    [improvise] { $object } can't be tapped for improvise
    [convoke] { $object } can't be tapped for convoke
   *[waterbend] { $object } can't be tapped for waterbend
}
errors-no-convoke = this spell doesn't have convoke
errors-no-improvise = this spell doesn't have improvise
errors-no-delve = this spell doesn't have delve
errors-no-waterbend-to-tap = this spell has no waterbend cost to pay by tapping
errors-not-in-graveyard = { $object } isn't in your graveyard
errors-tap-too-many-creatures = more creatures tapped than mana they can pay for
errors-no-waterbend-ability = this ability has no waterbend cost
errors-tapped-for-tap-symbol = { $card } is tapped for {"{"}T{"}"} in this cost
errors-cant-tap-to-pay = { $object } can't be tapped to pay for this
errors-more-creatures-than-mana = more creatures than mana in the activation cost
errors-only-mana = this cost is paid only with mana
errors-not-waterbend-cost = this isn't a waterbend cost

## Targets (rule 115).

errors-targets-at-random = its targets are chosen at random: name none
errors-no-random-target = there's no legal target to choose at random
errors-targets-not-together = those targets can't all be chosen together
# $rule: what the targets must satisfy together (together-*).
errors-targets-not-together-because = those targets can't be chosen together ({ $rule })
# $what: what must be among the targets ("Flagbearer").
errors-must-target = at least one { $what } must be chosen as a target if able
# $options: the modes that can be chosen (options-*).
errors-choose-mode-of = choose a mode: { $options }

## Applying an action (engine/mod.rs).

errors-replacement-order-nested = a replacement order can't wrap another
errors-choose-one-of-modes = choose one of the modes: { $options }
errors-opponent-chooses-mode = an opponent chooses this spell's mode (rule 700.2e)
errors-chosen-player-chooses-mana = the player that mana is added for chooses it (rules 605.3a, 106.4)
errors-opponent-chooses-target = an opponent chooses that target (rules 601.2c, 602.2b)
errors-no-opponents-choice-target = there is no target an opponent could choose for it
errors-spell-no-mode = the spell has no mode

## The turn (rules 500-514).

errors-cant-untap = { $object } can't untap this step
errors-chosen-twice = { $object } chosen twice
errors-untap-limit = that's more than an effect lets untap
errors-untap-all = every permanent that can untap untaps, except those you may keep tapped
errors-choose-exactly-cards = choose exactly { $count } { $count ->
    [one] card
   *[other] cards
}
errors-not-in-hand = { $object } is not in your hand

## Choices as a permanent enters (rules 614.12, 607.2, 303.4f, 707).

errors-aura-choose-one = choose exactly one object for the Aura to enchant
errors-aura-cant-enchant = the Aura can't enchant { $object }
errors-copy-choose-one = choose one of the candidates to copy, or none
errors-choose-one-candidate = choose one of the candidates
errors-cant-be-chosen = { $object } can't be chosen
errors-exile-this-way = { $object } can't be exiled this way (or is chosen twice)
errors-exile-up-to = exile up to { $max }
errors-exile-at-least = exile at least { $min }
# $players: the players, as an "or" list.
errors-choose-player-among = choose a player among { $players }
errors-pay-life-or-tapped = choose 1 to pay the life or 0 to have it enter tapped
errors-need-life = need { $life } life to pay
errors-no-commander = you have no commander, so a cost that refers to its color identity can't be paid
errors-opponent-cant-gain-life = an opponent can't gain life, so a cost that has them gain life can't be paid
errors-need-energy = need { $count } energy to pay
errors-nothing-to-unattach = nothing attached to unattach
errors-name-unattach = name which one to unattach
errors-mill-cost = { $count ->
    [one] your library has no cards
   *[other] your library has fewer than { $count } cards
}
errors-may-enter-tapped = choose 1 to have it enter tapped or 0 not to
errors-behold-or-tapped = choose 1 to behold or 0 to have it enter tapped
errors-nothing-to-behold = nothing to behold
errors-riot-answer = choose 1 for the +1/+1 counter or 0 for haste
errors-tribute-answer = answer 1 to put the counters on it (pay tribute) or 0 not to
errors-unleash-answer = choose 1 for the +1/+1 counter or 0 for none
errors-attack-target-answer = choose one of the things it can attack
errors-counter-choice = choose one of the kinds of counter offered
errors-choose-number-range = choose a number from { $min } to { $max }
errors-odd-even-answer = choose 0 for even or 1 for odd
errors-choose-life-amount = choose how much life to pay
errors-cant-pay-life = can't pay { $life } life
errors-pay-only-color = only { $mana } mana can pay this
errors-pay-how-many-times = say how many times to pay it (at least once), or decline
errors-choose-option-range = choose an option from 0 to { $max }
# $options: the names or types offered, as an "or" list.
errors-choose-one-of = choose one of { $options }
# $name: what the player answered, as they wrote it.
errors-not-card-type = "{ $name }" isn't a card type
errors-not-basic-land-type = "{ $name }" isn't a basic land type
errors-not-land-type = "{ $name }" isn't a land type
errors-not-nonbasic-land-type = "{ $name }" isn't a nonbasic land type
errors-not-other-basic-land-type = "{ $name }" isn't another basic land type
errors-not-planeswalker-type = "{ $name }" isn't a planeswalker type
errors-not-creature-type-quoted = "{ $name }" isn't a creature type
errors-choose-color-index = choose a color (0-4)
errors-choose-another-color = choose a color (0-4) other than the first one chosen
errors-choose-0-or-1 = choose 0 or 1
errors-choose-0-to-max = choose from 0 to { $max }
errors-choose-non-empty-name = choose a non-empty name
errors-not-card-name = "{ $name }" isn't the name of a card
# $what: errors-a-*-card.
errors-not-name-of = "{ $name }" isn't the name of { $what }
errors-a-nonland-card = a nonland card
errors-a-land-card = a land card
errors-a-creature-card = a creature card
errors-a-artifact-card = an artifact card
errors-a-nonbasic-land-card = a nonbasic land card
errors-a-not-basic-land-card = a card other than a basic land card
errors-a-nonartifact-nonland-card = a nonartifact, nonland card
errors-a-noncreature-nonland-card = a noncreature, nonland card

## Choices while a spell or ability resolves (rule 608.2d).

errors-choose-any-in-hand = choose any number of cards in your hand
errors-choose-among-discarded = choose among the discarded cards
errors-order-all-permanents = order all of the permanents
errors-order-all-cards = order all of the cards
errors-choose-top-in-order = choose the cards to put on top, in order
errors-choose-one-or-none = choose one of the candidates, or none
errors-behold-one-or-none = behold one of the candidates, or none
errors-choose-blight = choose one creature you control to blight
errors-choose-exactly-candidates = choose exactly { $count } of the candidates
errors-choose-among-looked-at = choose among the cards looked at
errors-choose-any-candidates = choose any number of the candidates
errors-choose-between-candidates = choose between { $min } and { $max } of the candidates
errors-choose-up-to-candidates = choose up to { $max } of the candidates
errors-choose-between-exiled = choose between { $min } and { $max } of the exiled cards
errors-choose-among-candidates = choose among the candidates
# $kind: a card type as a noun for $count objects (type-*).
errors-choose-exactly-of-type = choose exactly { $count } { $kind }
errors-divide-damage = list exactly { $amount } of the candidates, one entry per point of damage
errors-distribute-counters = list exactly { $count } of the candidates, one entry per counter
errors-cost-sacrifices-nothing = this cost sacrifices nothing
errors-name-permanent-to-sacrifice = name { $count ->
    [one] one
   *[other] { $count }
} of the permanents this cost may sacrifice
errors-name-evidence = name the cards collecting evidence { $n } in one CollectEvidence
errors-name-cards-to-discard = name { $count ->
    [one] { $count } different card
   *[other] { $count } different cards
} in your hand to discard
errors-cost-no-evidence = this cost doesn't collect evidence
errors-exile-from-graveyard = exile { $count } different { $count ->
    [one] card
   *[other] cards
} from your graveyard
# $object: an object's number.
errors-not-on-battlefield-to-sacrifice = { $object } isn't on the battlefield to sacrifice
# $name: what the player answered.
errors-not-creature-type = { $name } is not a creature type
# $kind: a creature type.
errors-creature-type-other-than = choose a creature type other than { $kind }
# $options: the types offered, as an "or" list.
errors-not-one-of = { $name } is not one of { $options }
errors-not-basic-land-type-name = { $name } is not a basic land type
# $kind: a creature type.
errors-new-type-cant-be = the new creature type can't be { $kind }
errors-answer-below = answer an option below { $options }
errors-choose-a-color = choose at least one color
errors-number-at-least = choose a number no lower than { $min }
# $high: the high bid.
errors-bid-more = bid more than { $high } life, or 0 to let the high bid stand
errors-must-cast = it can be cast, so it must be
# $what: the only permanents that may give mana for it ("lands you control").
errors-mana-only-from = only mana abilities of { $what } can be activated for it
errors-mana-must-be-spent = the mana those abilities produce must all be spent on it
errors-target-must-change = the target must change to another legal target
errors-division-unchanged = the original division can't change: each target's share must go to one new target
errors-choose-with-counters = choose among the permanents and players with counters, once each
errors-activate-mana-of-these = activate a mana ability of one of the permanents still to be activated
errors-must-activate-mana = a mana ability of one of them can be activated, so it must be
errors-cast-the-copy = cast the copy the effect made
errors-cast-transformed-not-back = it's cast transformed, not as a modal back face
# $rule: what the chosen objects must satisfy together (together-*).
errors-not-together-because = those can't be chosen together ({ $rule })
errors-play-offered-land = play one of the offered lands

## Combat (rules 506-510).

errors-its-tapped = it's tapped
errors-battle-cant-attack = a battle can't attack
errors-summoning-sickness = summoning sickness
errors-has-defender = it has defender
errors-effect-cant-attack = an effect says it can't attack
errors-only-some-attack = only some creatures can attack this combat
errors-max-attackers-each-combat = no more than { $max ->
    [one] one creature
   *[other] { $max } creatures
} can attack that each combat
errors-max-attackers = no more than { $max ->
    [one] one creature
   *[other] { $max } creatures
} can attack that way each combat
errors-attack-unless-others = it can't attack unless { $count ->
    [one] another such creature attacks
   *[other] { $count } other such creatures attack
}
errors-attack-alone = it can only attack alone
errors-attacks-if-able = it attacks if able
errors-attacks-if-others-attack = it attacks if able, since another creature attacks
errors-attacks-that-if-able = it attacks that if able
errors-attack-with-at-least-one = at least one creature must attack that player or their planeswalker if able
errors-a-requirement = a requirement
# $action: "attack" or "block", a selector.
errors-no-combat-cost = { $action ->
    [block] there is no cost to block
   *[attack] there is no cost to attack
}
errors-combat-cost-no-part = { $action ->
    [block] the cost to block has no such part
   *[attack] the cost to attack has no such part
}
errors-declared-twice = declared twice
errors-not-creature-on-battlefield = not a creature on the battlefield
errors-dont-control-it = you don't control it
errors-attack-opponent-only = can only attack an opponent
errors-effect-cant-attack-player = an effect says it can't attack that player
errors-not-opponents-planeswalker = not an opponent's planeswalker
errors-not-opponents-battle = not a battle an opponent protects
errors-effect-cant-attack-that = an effect says it can't attack that
# $requirement: the requirement disobeyed (errors-attacks-*). $obeyed, $best:
# how many requirements the declaration obeys, and the most any could.
errors-attack-requirements = { $requirement } (rule 508.1d): attackers must obey as many requirements as possible: { $obeyed } obeyed, { $best } possible
errors-blocks-twice = it blocks that attacker twice
# Rules 509.1d-f: answering blocks another player chose: pay for exactly those, or name none to refuse.
errors-blocks-as-proposed = name exactly the blocks proposed to pay for them, or none to refuse
errors-attackers-as-chosen = attack with exactly the creatures chosen, or with none to refuse a cost to attack
errors-cant-attack-together = those creatures cannot all attack, or others must
errors-max-blocks = it can block only { $max ->
    [one] one creature
   *[other] { $max } creatures
}
errors-blocks-if-able = it blocks if able
errors-blocks-that-if-able = it blocks each attacker it's told to if able
errors-blocked-if-able = it must be blocked if able
errors-blocked-by-more-if-able = it must be blocked by more creatures if able
# $requirement: the requirement disobeyed (errors-blocks-*, errors-blocked-*).
# $obeyed, $best: as for errors-attack-requirements.
errors-block-requirements = { $requirement } (rule 509.1c): blocks must obey as many requirements as possible: { $obeyed } obeyed, { $best } possible
errors-max-blockers = the attacker can't be blocked by more than { $max ->
    [one] one creature
   *[other] { $max } creatures
}
errors-max-blocking-creatures = no more than { $max ->
    [one] one creature
   *[other] { $max } creatures
} can block each combat
errors-menace = the attacker has menace and needs two or more blockers
errors-min-blockers = the attacker can't be blocked except by { $min } or more creatures
errors-all-must-block = the attacker can't be blocked unless all creatures its defending player controls block it
errors-block-unless-others = it can't block unless { $count ->
    [one] another such creature blocks
   *[other] { $count } other such creatures block
}
errors-assign-exactly = assign exactly { $amount } damage, not { $total }
errors-assign-as-though-unblocked = it assigns all its combat damage as though it weren't blocked
errors-assign-to-one-creature = all of its combat damage goes to one creature
# $target: an object id or a player.
errors-listed-twice = { $target } listed twice
errors-not-blocking-or-attacked = { $target } is neither blocking it nor, with trample, what it attacks
errors-lethal-before-trample = { $object } must be assigned lethal damage ({ $lethal }) before any tramples over
# $needed: damage equal to the planeswalker's loyalty; $object: the planeswalker.
errors-loyalty-before-player = { $object } must be assigned { $needed } damage before any is assigned to its controller
errors-battle-cant-block = a battle can't block
errors-effect-cant-block = an effect says it can't block
errors-not-attacking-you = that creature isn't attacking you
errors-unblockable = the attacker can't be blocked this turn
errors-cant-be-blocked-by-it = the attacker can't be blocked by it
errors-attacker-flying = the attacker has flying
errors-attacker-protection = the attacker has protection from it
errors-attacker-intimidate = the attacker has intimidate
errors-attacker-fear = the attacker has fear
errors-attacker-horsemanship = the attacker has horsemanship
# $land: a land the defending player controls that the attacker's landwalk
# names (rule 702.14c).
errors-attacker-landwalk = the attacker has landwalk ({ $land })
# Rule 702.28b.
errors-shadow = only creatures with shadow can block or be blocked by creatures with shadow

## Casting spells and activating abilities, paying costs (rules 601-602, 118).

errors-split-second = a spell with split second is on the stack
# $source: what says lands can't be played.
errors-cant-play-lands = lands can't be played ({ $source })
errors-cant-sacrifice-for-costs = that permanent can't be sacrificed to pay this cost ({ $source })
errors-no-evidence-cost = no cost here collects evidence
errors-same-object-several-costs = the same object can't pay for several costs
errors-cant-be-sacrificed = { $card } can't be sacrificed
errors-tapped-by-tap-symbol = { $card } is tapped by {"{"}T{"}"}
errors-not-blightable = { $object } isn't a creature you control to blight
errors-name-blight = name a creature you control to blight
errors-x-at-most = X can't be greater than { $max }
errors-x-at-least = X can't be less than { $min }
errors-cant-discard-for-this = { $card } can't be discarded for this
errors-discard-or-life-not-both = discard a card or pay life, not both
errors-discard-or-life = name a card to discard or pay { $life } life (AdditionalCost::PayLife)
errors-sacrifice-or-discard = sacrifice a matching permanent or discard a matching card
errors-already-untapped = { $card } is already untapped
errors-cant-become-untapped = { $card } can't become untapped
# $mana: a mana cost in symbols ("{2}{U}").
errors-no-secret-type = you didn't secretly choose a creature type for it
errors-no-secret-player = you didn't secretly choose a player for it
errors-name-reveal = name a card in your hand to reveal
errors-name-exile = name a permanent to exile
errors-cant-exile-for-this = { $object } can't be exiled for this
errors-cant-sacrifice-for-this = { $object } can't be sacrificed for this
errors-name-sacrifices = name { $count } { $count ->
    [one] permanent
   *[other] permanents
} to sacrifice
errors-no-card-to-discard = not enough cards in hand to discard
errors-life-cant-change = your life total can't change
errors-name-return = name one matching permanent you control to return
errors-name-put-into-graveyard = name { $count ->
    [one] one matching card
   *[other] { $count } different matching cards
} to put into a graveyard
errors-cost-no-put-into-graveyard = the cost doesn't ask for a card to be put into a graveyard
errors-name-exactly-to-tap = name exactly { $count } { $count ->
    [one] permanent
   *[other] permanents
} to tap
errors-name-at-most-to-tap = name at most { $count } { $count ->
    [one] permanent
   *[other] permanents
} to tap
errors-cant-tap-for-this = { $object } can't be tapped for this
errors-tap-total-power = the permanents tapped must have total power { $power } or greater
errors-name-to-untap = name exactly { $count } tapped { $count ->
    [one] permanent
   *[other] permanents
} to untap
errors-cant-untap-for-this = { $object } can't be untapped for this
errors-exiled-requirement = the exiled cards don't meet the cost's requirement
errors-exert-permanent = only a permanent can be exerted
errors-sacrifice-at-least = sacrifice at least { $min }
errors-discarded-requirement = the discarded cards don't meet the cost's requirement
errors-discard-count = { $count ->
    [one] name one card to discard
   *[other] name { $count } different cards to discard
}
errors-revealed-requirement = the revealed cards don't meet the cost's requirement
errors-tapped-requirement = the tapped permanents don't meet the cost's requirement
errors-reveal-count = { $count ->
    [one] name one card to reveal
   *[other] name { $count } different cards to reveal
}
errors-sacrificed-requirement = the sacrificed permanents don't meet the cost's requirement
errors-choose-cost-object = choose one object the cost asks for
errors-behold-count = behold { $count } different matching objects
errors-cant-behold = { $object } can't be beheld for this
errors-exile-or-pay = exile exactly { $count }, or pay the mana
# $counters: counters in words ("two +1/+1 counters").
errors-need-counters = need { $counters }
errors-one-remove-counters-cost = only one "remove counters" cost can be paid at a time
errors-cost-no-counters = the cost doesn't ask for counters to be removed
errors-cost-no-sacrifice = the cost doesn't ask for a sacrifice
errors-cost-no-discard = the cost doesn't ask for a discard
errors-cost-no-exile = the cost doesn't ask to exile anything
errors-cost-no-blight = the cost doesn't ask to blight
errors-cost-no-choice = the cost doesn't ask for an object to be chosen
errors-cost-no-tap = the cost doesn't ask for permanents to be tapped
errors-cost-no-untap = the cost doesn't ask for permanents to be untapped
errors-name-counters = name exactly { $count } { $count ->
    [one] counter
   *[other] counters
} to remove
errors-lacks-counters = { $card } doesn't have those counters to remove
errors-counters-from-one-object = the counters to remove must all be on the same object
errors-cant-lose-counters = those counters can't be removed from { $card }
errors-choose-permanent-type = choose the permanent type it's cast as
errors-permanent-type-used = it can't be cast as that permanent type this way now
errors-cant-have-counters-cost = { $card } can't have those counters put on it
# $count: how many mana the ability makes.
errors-mana-combination = { $card } needs a color chosen for each of its { $count } mana
errors-mana-different-colors = { $card }'s { $count } mana are to be of different colors
# $kinds: mana types in words, as an "or" list.
errors-mana-choice = { $card } needs a choice of { $kinds } mana
errors-triggered-mana-choice = choose { $kinds } mana for the triggered mana ability
# $index: the ability's index on the object.
errors-not-mana-ability = ability { $index } of { $card } is not a mana ability
errors-mana-ability-not-now = { $card }'s mana ability can't be activated now
errors-ability-prohibited = { $card }'s ability can't be activated
errors-ability-once-per-turn = ability { $index } of { $card } was already activated this turn
errors-ability-once-ever = { $card }'s ability was already activated
errors-no-alternative-spell-cost = nothing lets this spell's mana cost be paid another way now
errors-one-cost-with-options = only one cost with options is supported per spell or ability
errors-name-one-option = name one option for the cost with options, and only one
errors-choose-cost-option = choose which of the { $count } options of the cost to pay
errors-no-alternative-cost = { $card } has no alternative cost
errors-alternative-condition = the alternative cost's condition isn't met
errors-no-flash-surcharge = { $card } has no flash surcharge
errors-no-own-flash = { $card } can't be cast as though it had flash by an ability of its own
errors-life-cost-once = { $card }'s life cost can be paid once
errors-no-life-payment = { $card } offers no life payment for this spell
errors-no-mana-for-counters = { $card } offers no payment of mana for counters for this spell, or it was named twice
# $cost: a mana cost in symbols.
errors-phyrexian-count = the cost { $cost } has only { $count } mana { $count ->
    [one] symbol
   *[other] symbols
} payable with life as named
errors-no-such-special-action = no such special action
errors-special-action-only-mana = this special action takes only mana
errors-no-free-cast = nothing lets this be cast without paying its mana cost
errors-cast-max-mana-value = a spell cast this way must have mana value { $max } or less
errors-cant-cast-this-way = { $card } can't be cast this way
# $source: the object whose ability or effect the player named as what lets
# them play $card.
errors-not-permitted-by = { $source } doesn't let you play { $card } this way
errors-played-by-resolving-effect = this card is played by the effect that's resolving, not by { $source }
# $way: errors-by-*.
errors-cast-this-way-by = a spell cast this way is cast by { $way }
errors-nothing-lets-cast-by = nothing lets this be cast by { $way }
errors-by-life-equal-mana-value = paying life equal to its mana value
errors-by-waterbending-mana-value = waterbending {"{"}X{"}"}, X its mana value
errors-isnt-creature-type = { $name } isn't a creature type
errors-choose-one-creature-type = choose one creature type
errors-cost-no-creature-type = the cost doesn't ask for a creature type
errors-unknown-card = an unknown card can't be cast
errors-cant-be-cast = { $card } can't be cast
errors-legendary-sorcery = a legendary sorcery or instant needs a legendary creature or planeswalker
# $source: what says it can't be cast.
errors-cant-be-cast-because = { $card } can't be cast ({ $source })
errors-cant-be-cast-now = { $card } can't be cast now
errors-one-mode-or-several = give either one mode or several
errors-no-optional-cost = { $card } has no optional additional cost
errors-cost-no-return = the cost doesn't ask for a permanent to be returned
errors-ability-not-modal = this ability isn't modal
errors-choose-ability-mode = choose one of the { $count } modes of { $card }'s ability
errors-mode-already-chosen = that mode has already been chosen
errors-ability-not-now = { $card }'s ability can't be activated now
errors-ability-cost-extras = an ability's cost has no kicker, flash surcharge, convoke, improvise, delve, casualty, teamwork or counters to remove
errors-ability-no-alternative-cost = this ability has no alternative cost
