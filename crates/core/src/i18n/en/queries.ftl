# The other queries' labels: casting, costs, targets, abilities,
# special actions, mana, playable cards, attacks and the board view.
#
# $cost, $mana and $symbol values are mana symbols ("{1}{R}") or a cost
# already in words; $name, $card, $source and $door are card names.

## An object as a label names it.

object-face-down-spell = a face-down spell
object-face-down-creature = a face-down creature
object-face-down-land = a face-down land
object-face-down-card = a face-down card

## Choosing modes (rule 700.2).

# A number of modes to choose from $min to $max ("1 to 3").
modes-span = { $min } to { $max }
modes-choose-one = Choose one
# $count is a number or a span of numbers (modes-span).
modes-choose = Choose { $count }
# Rule 700.2d: "choose one. If [condition], choose [N] instead": $more is
# a number or a span.
modes-choose-more = Choose { $count } ({ $more } if its condition is met)
# Rule 700.2i: $pawprints is the {P} symbols of the budget.
modes-choose-pawprints = Choose up to { $pawprints } worth of modes
# Rule 700.2d: $prompt is one of the modes-choose messages.
modes-repeatable = { $prompt } (a mode may be chosen more than once)
# Rule 700.2: an activated ability's "choose one that hasn't been chosen".
modes-choose-one-not-chosen = Choose one that hasn't been chosen
modes-choose-one-not-chosen-this-turn = Choose one that hasn't been chosen this turn
# Rule 700.2h: a mode's line ($mode, card text) and its additional cost.
modes-with-cost = { $mode } (+{ $cost })

## Casting a spell (queries::cast_info, queries::pending_cast).

# A face, half or other part of a card to cast: its name and mana cost.
cast-name-and-cost = { $name } { $cost }
cast-choose-face = Choose a face
cast-choose-door = Choose a door to cast
cast-choose-half = Choose a half to cast
cast-fused = Cast both halves (fuse) { $cost }
cast-choose-permanent-type = Choose the card type it's cast as
cast-choose-permission = Choose the effect that lets you play it
# $kind: a card type ("creature").
cast-as-permanent-type = As the { $kind } spell
cast-inset-adventure = Adventure
cast-inset-omen = Omen
# Rules 716.3 / 721.3: $kind is cast-inset-adventure or cast-inset-omen.
cast-as-inset = Cast as its { $kind }, { $name } { $cost }
cast-prototyped = Cast prototyped, { $cost } { $power }/{ $toughness }
# Rule 702.194a.
cast-teamwork-modes = Teamwork { $count }: tap creatures with total power { $count } or more to choose { $modes }
cast-choose-x = Choose X
cast-choose-x-life = Choose X (you pay X life)
cast-choose-x-casualty = Choose X (for casualty X: sacrifice a creature with power X or greater)
cast-kicker = Kicker { $cost }
cast-multikicker = Multikicker { $cost } (any number of times)
cast-alternative = Pay { $cost } instead of its mana cost
# Rules 118.9 / 601.2h: $sources names the permanents ("Treasure permanents").
cast-alternative-mana-from = Pay { $cost } instead of its mana cost, with mana from { $sources } only
cast-mana-from = Spend only mana produced by { $sources } to cast it
cast-cant-spend-mana = You can't spend mana to cast it
cast-life-or-pay = Pay { $life } life instead of { $mana }
cast-offspring = Offspring { $cost }: create a 1/1 token copy as it enters
cast-buyback = Buyback { $cost }: return it to your hand as it resolves
cast-squad = Squad { $cost }: create a token copy as it enters for each time you pay
cast-repeatable-cost = Pay { $cost } any number of times
cast-replicate = Replicate { $cost }: copy it for each time you pay
# $gift is the card's gift line ("Gift a Food").
cast-gift = { $gift }: promise it to your opponent
cast-assist = Assist: ask your opponent to help pay
cast-optional-cost = Also { $cost }
cast-flash-surcharge = Pay { $cost } more to cast it as though it had flash
cast-own-flash = Cast it as though it had flash by its own ability, not by another effect
cast-flashback = Casting with flashback { $cost }
cast-plotted = Casting a plotted card without paying its mana cost
# Which of the mana already made pays this cost.
pay-with-mana = Pay { $cost }
cast-phyrexian-one = Pay 2 life for { $symbol }
cast-phyrexian-several = Phyrexian mana paid with 2 life each
cast-life-for-mana-several = Mana symbols paid with 2 life each
cast-foretell = Foretell { $action }
cast-foretell-detail = Pay { $action } and exile it face down now; cast it on a later turn for { $cost }
cast-foretell-detail-unpayable = Pay { $action } and exile it face down now; it has no foretell cost to cast it for later
cast-plot = Plot { $cost }
cast-plot-detail = Exile it now; cast it for free on a later turn
cast-suspend = Suspend { $count }—{ $cost }
cast-suspend-detail = Exile it with { $count ->
    [one] a time counter
   *[other] { $count } time counters
}; remove one each upkeep, and cast it for free when the last is removed
cast-suspend-x-detail = Exile it with X time counters (X can't be 0); remove one each upkeep, and cast it for free when the last is removed
# Rules 118.8 / 601.2b: $source is the permanent offering it.
cast-life-for-reduction = Pay { $life } life ({ $source }): { $mana } less
cast-mana-for-counters = Pay any amount of mana ({ $source }): that many { $counter } counters
cast-pending-miracle = Casting it for its miracle cost { $mana }
cast-pending-madness = Casting it for its madness cost { $mana }
cast-pending-free = Casting it without paying its mana cost
# Rule 118.9: $costs is the offered cost's parts.
cast-pending-rather = Casting it rather than paying its mana cost: { $costs }

## Keywords' alternative costs (rule 118.9), by name.

cast-keyword-warp = Warp
cast-keyword-blitz = Blitz
cast-keyword-dash = Dash
cast-keyword-mayhem = Mayhem
cast-keyword-free = Free
cast-keyword-airbend = Airbend
cast-keyword-foretell = Foretell
cast-keyword-waterbend = Waterbend
cast-keyword-life = Life
cast-keyword-harmonize = Harmonize
cast-keyword-emerge = Emerge
cast-keyword-bestow = Bestow
cast-keyword-mutate = Mutate
cast-keyword-overload = Overload
cast-keyword-cleave = Cleave
cast-keyword-disturb = Disturb
cast-keyword-more-than-meets-the-eye = More Than Meets the Eye
cast-escalate = Escalate—{ $costs }: paid for each mode beyond the first
cast-entwine = Entwine—{ $costs }: choose every mode
cast-splice = Splice { $card } onto it ({ $costs })
cast-offering = offering: you may sacrifice one of these to pay the difference in mana costs, at any time you could cast an instant
cast-keyword-freerunning = Freerunning
cast-keyword-escape = Escape
cast-keyword-flashback = Flashback
cast-keyword-evoke = Evoke
cast-keyword-impending = Impending
cast-keyword-morph = Morph
cast-keyword-disguise = Disguise
cast-keyword-sneak = Sneak
cast-keyword-web-slinging = Web-slinging
cast-keyword-beam-me-up = Beam me up
# An alternative cost a permanent allows, when the permanent is gone.
cast-keyword-alternative-cost = Alternative cost
# What a keyword's alternative cost does or is, after the cost.
cast-note-evoke = it's sacrificed when it enters
cast-note-impending = it enters with time counters and isn't a creature until the last is removed
cast-note-morph = cast face down as a 2/2 creature
cast-note-disguise = cast face down as a 2/2 creature with ward {"{"}2{"}"}
cast-note-mana-value = its mana value
# What morph and disguise cast it face down as.
cast-face-down-morph = a 2/2 creature
cast-face-down-disguise = a 2/2 creature with ward {"{"}2{"}"}
cast-without-paying = without paying its mana cost
cast-life-equal-to-mana-value = life equal to its mana value
# The permanent sneak, web-slinging and beam me up return.
cast-returned-sneak = an unblocked attacker you control
cast-returned-web-slinging = a tapped creature you control
cast-returned-beam-me-up = a creature you control
cast-return-to-hand = return { $what } to its owner's hand
# A cost and what it does ("{3} (cast face down as a 2/2 creature)").
cast-cost-with-note = { $cost } ({ $note })
# A keyword's alternative cost as a choice. $keyword is a cast-keyword
# message (lowercase inside a sentence).
cast-keyword-required = Casting it for its { $keyword } cost { $cost }
# (A cost without a keyword.)
cast-alternative-required = Casting it for its alternative cost: { $cost }
cast-keyword-face-down = Cast face down for { $cost } ({ $keyword }: { $what })
cast-keyword-instead = { $keyword } { $cost } instead of its mana cost
cast-keyword-instead-note = { $keyword } { $cost } instead of its mana cost ({ $note })
# Costs paid as it's cast (lowercase: shown capitalized as a prompt).
cast-casualty = casualty { $count }: you may sacrifice a creature with power { $count } or greater (it's copied)
cast-casualty-x = casualty X: you may sacrifice a creature with power X or greater (it's copied)
cast-conspire = conspire: you may tap two untapped creatures that share a color with it (it's copied)
cast-teamwork = teamwork { $count }: you may tap creatures with total power { $count } or more
cast-improvise = improvise: tap artifacts to pay {"{"}1{"}"} each (optional)
cast-convoke = convoke: tap creatures to pay {"{"}1{"}"} or one mana of their color each (optional)
cast-delve = delve: exile cards from your graveyard to pay {"{"}1{"}"} each (optional)
cast-harmonize = you may tap an untapped creature you control to reduce the cost by its power
cast-emerge = sacrifice a creature; the cost is reduced by its mana value

## What a cost asks the client to choose (queries::CostChoice), in
## lowercase: a prompt shows it capitalized. $what is the objects in words.

cost-choice-choose = choose { $what }
cost-choice-choose-creature-type = choose a creature type
cost-choice-exile-exactly = exile { $count } { $what }
cost-choice-exile-at-least = exile { $count } or more { $what }
cost-choice-exile-up-to = exile up to { $count } { $what }
cost-choice-exile-x = exile X { $what }
cost-choice-exile-any-number = exile any number of { $what }
# A cost and a requirement of what it names together ($condition).
cost-choice-with-condition = { $cost } { $condition }
cost-choice-with-total-mana-value = { $cost } with total mana value { $value }
cost-choice-sacrifice = sacrifice { $what }
cost-choice-sacrifice-exactly = sacrifice { $count } { $what }
cost-choice-sacrifice-at-least = sacrifice { $count } or more { $what }
cost-choice-sacrifice-or-pay = sacrifice { $what } or pay { $mana }
cost-choice-behold-or-pay = behold { $what } or pay { $mana }
cost-choice-discard-a-card = discard a card
cost-choice-discard-x = discard X cards
cost-choice-discard-x-matching = discard X { $what }
cost-choice-discard-count = discard { $count } { $what }
cost-choice-discard-count-same-name = discard { $count } { $what } with the same name
cost-choice-sacrifice-x = sacrifice X { $what }
cost-choice-discard = discard { $what }
cost-choice-tap-one = tap { $what }
cost-choice-tap = tap { $count } untapped { $what }
cost-choice-tap-sharing-a-creature-type = tap { $count } untapped { $what } that share a creature type
cost-choice-unattach = unattach { $what }
cost-choice-return = return { $what } to its owner's hand
cost-choice-return-x = return X { $what } to their owner's hand
cost-choice-return-count = return { $count } { $what } to their owner's hand
cost-choice-put-into-graveyard = put { $what } into its owner's graveyard
cost-choice-put-into-graveyard-count = put { $count } { $what } into their owners' graveyards
cost-choice-put-on-top = put { $what } on top of its owner's library
cost-choice-put-on-top-count = put { $count } { $what } on top of their owners' libraries
cost-choice-put-on-bottom = put { $what } on the bottom of its owner's library
cost-choice-put-on-bottom-count = put { $count } { $what } on the bottom of their owners' libraries
cost-choice-tap-x = tap X untapped { $what }
cost-choice-tap-any-number = tap any number of untapped { $what }
cost-choice-tap-total-power = tap any number of untapped { $what } with total power { $power } or greater
cost-choice-tap-or-pay = tap { $what } or pay { $mana }
cost-choice-crew = crew { $count }: tap other creatures with total power { $count } or more
cost-choice-saddle = saddle { $count }: tap other creatures with total power { $count } or more
cost-choice-reveal = reveal { $what } from your hand
cost-choice-reveal-count = reveal { $count } { $what } from your hand
cost-choice-reveal-count-sharing-a-color = reveal { $count } { $what } from your hand that share a color
cost-choice-exile = exile { $what }
cost-choice-exile-or-pay = exile { $what } or pay { $mana }
cost-choice-discard-or-pay = discard { $what } or pay { $mana }
cost-choice-discard-or-life = discard { $what } or pay { $life } life
cost-choice-sacrifice-or-discard = sacrifice { $sacrifice } or discard { $discard }
cost-choice-behold = behold { $what }
cost-choice-behold-and-exile = behold { $what } and exile it
cost-choice-forage = forage: exile three cards from your graveyard or sacrifice a Food
cost-choice-forage-or-pay = forage (exile three cards from your graveyard or sacrifice a Food) or pay { $mana }
cost-choice-collect-evidence = collect evidence { $count }: exile cards with total mana value { $count } or more from your graveyard
cost-choice-collect-evidence-x = collect evidence X: exile cards with total mana value X or more from your graveyard, X the total mana value of what the spell targets
cost-choice-blight = blight { $count }: put { $count ->
    [one] { $count } -1/-1 counter
   *[other] { $count } -1/-1 counters
} on a creature you control
cost-choice-blight-x = blight X: put X -1/-1 counters on a creature you control
cost-choice-blight-or-pay = blight { $count } or pay { $mana }
cost-choice-waterbend = waterbend { $mana }: tap artifacts and creatures to pay {"{"}1{"}"} each (optional)
cost-choice-tap-for-mana = tap untapped creatures you control to pay {"{"}1{"}"} each (optional)
# $counters is counters in words ("2 +1/+1 counters", "a counter").
cost-choice-remove-counters = remove { $counters } from among { $what }
cost-choice-remove-counters-from-one = remove { $counters } from { $what }
cost-choice-counters = { $count ->
    [one] a counter
   *[other] { $count } counters
}
# Rule 107.3a: X counters, X announced for the spell or ability.
cost-choice-x-counters-of-kind = X { $counter } counters
cost-choice-x-counters = X counters
# One of the counters a cost may remove: its kind and its permanent.
cost-choice-counter-from = { $counter } counter from { $name }
# The answer once the objects are picked.
cost-choice-done-crew = Crew
cost-choice-done-saddle = Saddle
cost-choice-done-teamwork = Teamwork
cost-choice-done-sacrifice = Sacrifice
cost-choice-done-exile = Exile
cost-choice-done-tap = Tap
cost-choice-done-collect-evidence = Collect evidence
cost-choice-done = Done
# The answer that picks nothing.
cost-choice-skip-teamwork = Don't use teamwork
cost-choice-skip-exile = Don't exile any
cost-choice-skip-tap = Don't tap any
cost-choice-skip-conspire = Don't conspire
cost-choice-skip-offering = Don't sacrifice
cost-choice-skip-casualty = Don't sacrifice
cost-choice-skip-harmonize = Don't tap a creature
cost-choice-pay-instead = Pay { $mana } instead
cost-choice-pay-life-instead = Pay { $life } life instead
cost-choice-pay-with-mana = Pay with mana

## Targets (queries::target_options).

# $target is the target in words, with its number.
targets-prompt = Choose { $target }
# $target: "3 damage among up to 3 targets", "2 +1/+1 counters among ...".
targets-prompt-divide = Divide { $target }
targets-prompt-distribute = Distribute { $target }
# "Any target" in a prompt to choose one.
targets-a-target = a target
targets-none-one = No target
# Which of several targets asked for in the same words it is, by its place in the sentence of the card, $text, that names them.
targets-which-of = { $place ->
    [1] First
    [2] Second
    [3] Third
    [4] Fourth
    [5] Fifth
   *[other] Number { $place }
} target: { $text }
targets-none-several = No targets
# Rule 601.2d: a total divided among up to $count targets.
targets-at-most = at most { $count } { $count ->
    [one] target
   *[other] targets
}
targets-exactly = exactly { $count } { $count ->
    [one] target
   *[other] targets
}
targets-no-legal = no legal targets
targets-only-legal = only { $count } legal { $count ->
    [one] target
   *[other] targets
}
# $what: what must be among the targets ("Flagbearer").
targets-must-include = at least one { $what }

## Abilities (queries::abilities).

# Rule 118.9: a cost that may be paid rather than the ability's.
abilities-alternative = Pay { $cost } rather than its cost
abilities-mana-prompt = Add which mana?
# The costs of an ability without oracle text, for a short button
# ("{T}, Sacrifice this").
abilities-cost-label = { $costs }

## Special actions (rule 116.2).

special-action = { $source }: pay { $cost }
special-action-costs = { $source }: { $cost }
special-stop-delayed-trigger = stop its delayed triggered ability
special-end-effect = end its effect
special-ignore-effect = ignore its effect until end of turn
special-unlock = Unlock { $door } { $cost }
special-companion = Put { $card } into your hand { $cost }
special-suspend = Suspend { $card }: { $count }—{ $cost }
special-face-up-mana-cost = Turn face up for its mana cost { $cost }
special-face-up-morph = Turn face up: morph { $cost }
special-face-up-morph-reveal = Turn face up: morph—reveal { $what }
special-face-up-morph-costs = Turn face up: morph—{ $costs }
special-face-up-megamorph = Turn face up: megamorph { $cost }
special-face-up-disguise = Turn face up: disguise { $cost }

## Paying mana (queries::auto_payment).

auto-pay-too-many-ways = too many ways to pay; choose mana sources by hand

## Playing cards (queries::playable_cards).

play-land = Play { $card }
play-cast = Cast { $card }
play-cast-disturb = Cast { $card } (disturb)
play-cast-converted = Cast { $card } (More Than Meets the Eye)
play-cast-cleave = Cast { $card } (cleave)
play-cast-overload = Cast { $card } (overload)
play-cast-fused = Cast { $card } fused
play-cast-bestow = Cast { $card } bestowed
play-cast-mutate = Cast { $card } mutating
play-land-plays-any = Any number of land plays this turn
play-land-plays-left = { $count ->
    [0] No land plays left this turn
    [one] 1 land play left this turn
   *[other] { $count } land plays left this turn
}

## What lets a card be used from outside the hand (queries::usable_elsewhere),
## on a small label: with cast-keyword-flashback and its like.

elsewhere-aftermath = Aftermath
elsewhere-embalm = Embalm
elsewhere-encore = Encore
elsewhere-eternalize = Eternalize
elsewhere-jump-start = Jump-start
elsewhere-on-adventure = On an adventure
elsewhere-plot = Plot
elsewhere-plotted = Plotted
elsewhere-prepared = Prepared
elsewhere-retrace = Retrace
elsewhere-scavenge = Scavenge
elsewhere-unearth = Unearth
elsewhere-from-hand = From opponent's hand
elsewhere-from-graveyard = From graveyard
elsewhere-from-exile = From exile
elsewhere-from-library = Top of library
elsewhere-from-command = Command zone

## Why a card or permanent can't be used now (queries::why_not): a sentence
## without its full stop, shown when a player tries. Other reasons are those
## of errors.ftl, capitalized.

why-not-mana = Not enough mana
why-not-targets = No legal targets
# $cost: a cost there's nothing to pay with (cost-choice-*: "discard a card").
why-not-cost = You can't { $cost }
why-not-sorcery-timing = Only in your main phase, with nothing on the stack
why-not-land-played = You can't play another land this turn
why-not-condition = The condition for casting it from there isn't met
why-not-tapped = It's tapped
why-not-summoning-sick = It has summoning sickness
why-not-loyalty = Not enough loyalty
why-not-loyalty-again = You've already activated one of its loyalty abilities this turn
why-not-now = You can't use it now

## Attacking (queries::attack_options).

# Rule 702.154a: $name is the attacking creature.
enlist-label = Enlist
enlist-prompt = { $count ->
    [one] Choose a creature for { $name } to enlist
   *[other] Choose up to { $count } creatures for { $name } to enlist, one for each instance of enlist
}
enlist-detail = Tap it as { $name } attacks; { $name } gets +X/+0 until end of turn, where X is its power.
exert-label = Exert
exert-detail = Exert { $name } as it attacks: it won't untap during your next untap step.
# Rule 702.22c: declaring attackers a band.
band-prompt = Choose creatures to attack as a band
band-detail = A creature that blocks one of them blocks them all. You divide the combat damage of a creature that blocks one with banding.
band-confirm = Attack as a band
# $bands: how many bands are formed already.
band-decline = { $bands ->
    [0] No band
   *[other] No other band
}
cost-choice-exile-paying-its-mana-cost = exile { $what } and pay its mana cost
