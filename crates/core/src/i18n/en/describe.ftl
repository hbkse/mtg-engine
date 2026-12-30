# Values in words: filters, target specs, costs, abilities, effects,
# counters, zones, mana (queries/describe.rs).
#
# Filters ("untapped Elf creature you control") are built from the inside
# out: a noun, then each modifier wrapped around it as its own message
# ({ $noun } is everything inside so far). $count is 1 for
# one object, 2 for several: it picks plural forms.

## Lists.

# "a, b and c": the last two joined, then the rest in front.
list-and = { $first } and { $last }
list-or = { $first } or { $last }
list-and-or = { $first } and/or { $last }
list-sep = { $first }, { $rest }
# "A, B, or C" (rule 118.8: a cost of several options).
list-or-serial = { $first }, or { $last }
list-nothing = nothing

## Card types (rule 300.1), as nouns.

type-artifact = { $count ->
    [one] artifact
   *[other] artifacts
}
type-battle = { $count ->
    [one] battle
   *[other] battles
}
type-creature = { $count ->
    [one] creature
   *[other] creatures
}
type-enchantment = { $count ->
    [one] enchantment
   *[other] enchantments
}
type-instant = { $count ->
    [one] instant
   *[other] instants
}
type-dungeon = { $count ->
    [one] dungeon
   *[other] dungeons
}
type-kindred = { $count ->
    [one] kindred
   *[other] kindreds
}
type-land = { $count ->
    [one] land
   *[other] lands
}
type-planeswalker = { $count ->
    [one] planeswalker
   *[other] planeswalkers
}
type-sorcery = { $count ->
    [one] sorcery
   *[other] sorceries
}

## Supertypes (rule 205.4).

supertype-basic = basic
supertype-legendary = legendary
supertype-world = world
supertype-snow = snow

## Colors (rule 105.1) and mana types.

color-white = white
color-blue = blue
color-black = black
color-red = red
color-green = green
color-colorless = colorless

## Keyword abilities (rule 702), as words inside a phrase ("with flying").

keyword-deathtouch = deathtouch
keyword-defender = defender
keyword-double-strike = double strike
keyword-first-strike = first strike
keyword-flash = flash
keyword-flying = flying
keyword-haste = haste
keyword-hexproof = hexproof
keyword-indestructible = indestructible
keyword-lifelink = lifelink
keyword-menace = menace
keyword-reach = reach
keyword-trample = trample
keyword-trample-over-planeswalkers = trample over planeswalkers
keyword-vigilance = vigilance
keyword-phasing = phasing
keyword-changeling = changeling
keyword-shroud = shroud
keyword-intimidate = intimidate
keyword-fear = fear
keyword-wither = wither
keyword-infect = infect
keyword-convoke = convoke
keyword-delve = delve
keyword-improvise = improvise
keyword-assist = assist
keyword-plainswalk = plainswalk
keyword-islandwalk = islandwalk
keyword-swampwalk = swampwalk
keyword-mountainwalk = mountainwalk
keyword-forestwalk = forestwalk
keyword-split-second = split second
keyword-paradigm = paradigm
keyword-epic = epic
keyword-decayed = decayed
keyword-devoid = devoid
keyword-fuse = fuse
keyword-cipher = cipher
keyword-shadow = shadow
keyword-horsemanship = horsemanship
keyword-banding = banding
keyword-daybound = daybound
keyword-nightbound = nightbound
keyword-start-your-engines = start your engines
keyword-compleated = compleated
keyword-rebound = rebound
keyword-jump-start = jump start
keyword-aftermath = aftermath
keyword-enlist = enlist
keyword-partner = partner
keyword-choose-a-background = choose a Background
keyword-doctors-companion = Doctor's companion
keyword-read-ahead = read ahead
keyword-flashback = flashback
keyword-warp = warp
keyword-disguise = disguise
keyword-unearth = unearth
keyword-encore = encore
keyword-foretell = foretell
keyword-disturb = disturb
keyword-evoke = evoke
keyword-mutate = mutate
keyword-kicker = kicker
keyword-cascade = cascade
keyword-skulk = skulk
keyword-escape = escape
keyword-cycling = cycling
keyword-equip = equip
keyword-embalm = embalm
keyword-eternalize = eternalize
keyword-awaken = awaken
keyword-soulbond = soulbond
keyword-suspend = suspend
keyword-umbra-armor = umbra armor
keyword-flanking = flanking
keyword-rampage = rampage
keyword-morph = morph
keyword-frenzy = frenzy
keyword-poisonous = poisonous
keyword-absorb = absorb
keyword-landwalk = landwalk
keyword-bands-with-other = bands with other
keyword-level-up = level up
keyword-madness = madness
keyword-fading = fading
keyword-vanishing = vanishing
keyword-modular = modular
keyword-cumulative-upkeep = cumulative upkeep
keyword-power-up = power-up
keyword-freerunning = freerunning
keyword-ward = ward
keyword-protection = protection

## Filters: nouns.

noun-permanent = { $count ->
    [one] permanent
   *[other] permanents
}
noun-spell = { $count ->
    [one] spell
   *[other] spells
}
noun-card = { $count ->
    [one] card
   *[other] cards
}
noun-object = { $count ->
    [one] object
   *[other] objects
}
# Rule 609.7a: a source of damage ("a red source").
noun-source = { $count ->
    [one] source
   *[other] sources
}
noun-token = { $count ->
    [one] token
   *[other] tokens
}
# A subtype standing for the noun ("Vehicles" in "artifact creatures
# and/or Vehicles").
noun-subtype = { $count ->
    [one] { $subtype }
   *[other] { $subtype ->
        [Ally] Allies
        [Army] Armies
        [Astartes] Astartes
        [Aurochs] Aurochs
        [Class] Classes
        [Custodes] Custodes
        [Cyberman] Cybermen
        [Cyclops] Cyclopes
        [Dauthi] Dauthi
        [Dwarf] Dwarves
        [Eldrazi] Eldrazi
        [Elf] Elves
        [Elk] Elk
        [Equipment] Equipment
        [Ferengi] Ferengi
        [Fish] Fish
        [Fox] Foxes
        [Fungus] Fungi
        [Harpy] Harpies
        [Hero] Heroes
        [Homunculus] Homunculi
        [Jellyfish] Jellyfish
        [Kavu] Kavu
        [Kithkin] Kithkin
        [Kor] Kor
        [Leech] Leeches
        [Locus] Loci
        [Mercenary] Mercenaries
        [Merfolk] Merfolk
        [Moonfolk] Moonfolk
        [Mouse] Mice
        [Myr] Myr
        [Nautilus] Nautiluses
        [Octopus] Octopuses
        [Ox] Oxen
        [Phoenix] Phoenixes
        [Plains] Plains
        [Platypus] Platypuses
        [Samurai] Samurai
        [Sheep] Sheep
        [Soltari] Soltari
        [Sphinx] Sphinxes
        [Spy] Spies
        [Starfish] Starfish
        [Thalakos] Thalakos
        [Treefolk] Treefolk
        [Vedalken] Vedalken
        [Walrus] Walruses
        [Werewolf] Werewolves
        [Wolf] Wolves
        [Xindi] Xindi
       *[other] { $subtype }s
    }
}
# Card types before the noun ("creature card", "artifact creature token").
filter-typed-noun = { $types } { $noun }
# Two card types that both hold ("artifact creature").
filter-types = { $first } { $second }

## Filters: modifiers.

filter-nontoken = nontoken { $noun }
filter-untapped = untapped { $noun }
filter-tapped = tapped { $noun }
filter-unblocked = unblocked { $noun }
filter-blocked = blocked { $noun }
filter-attacking = attacking { $noun }
filter-nonattacking = nonattacking { $noun }
# Rule 110.4: a card or spell of a permanent type ("permanent card").
filter-permanent = permanent { $noun }
filter-face-down = face-down { $noun }
filter-face-up = face-up { $noun }
# Rule 702.62b.
filter-suspended = suspended { $noun }
filter-multicolored = multicolored { $noun }
filter-monocolored = monocolored { $noun }
filter-exactly-colors = { $count ->
    [one] { $noun } that's exactly { $colors } colors
   *[other] { $noun } that are exactly { $colors } colors
}
# $kind is a card type, singular ("noncreature").
non-type = non{ $kind }
non-color = non{ $color }
# Rule 105.2c: none of the five colors ("colorless spell").
filter-colorless = colorless { $noun }
non-supertype = non{ $supertype }
# $words are negated characteristics joined by commas ("noncreature, nonland").
filter-negated = { $words } { $noun }
filter-supertype = { $supertype } { $noun }
filter-color = { $color } { $noun }
filter-subtype = { $subtype } { $noun }
non-subtype = non-{ $subtype }
filter-with = { $noun } with { $keyword }
filter-without = { $noun } without { $keyword }
filter-attacking-alone = { $noun } attacking alone
filter-blocking-alone = { $noun } blocking alone
filter-banded-with = { $noun } banded with { $other }
filter-in-combat = { $noun } in combat
filter-declared-this-combat = { $noun } declared as an attacker or blocker
filter-not-declared-this-combat = { $noun } not declared as an attacker or blocker
filter-attached-to-permanent = { $noun } attached to a permanent
# Rule 406.6: the cards the source exiled ("creature card exiled with this permanent").
filter-exiled-with-it = { $noun } exiled with this permanent
filter-mana-value = { $noun } with mana value { $value }
filter-mana-value-odd = { $noun } with odd mana value
filter-mana-value-even = { $noun } with even mana value
filter-mana-value-range = { $noun } with mana value { $min } to { $max }
filter-mana-value-at-most = { $noun } with mana value { $value } or less
filter-mana-value-at-least = { $noun } with mana value { $value } or greater
filter-power = { $noun } with power { $value }
filter-power-range = { $noun } with power { $min } to { $max }
filter-power-at-most = { $noun } with power { $value } or less
filter-power-at-least = { $noun } with power { $value } or greater
filter-toughness = { $noun } with toughness { $value }
filter-toughness-range = { $noun } with toughness { $min } to { $max }
filter-toughness-at-most = { $noun } with toughness { $value } or less
filter-toughness-at-least = { $noun } with toughness { $value } or greater
filter-greatest-power = { $count ->
    [one] { $noun } with the greatest power among creatures its controller controls
   *[other] { $noun } with the greatest power among creatures their controllers control
}
# $among: a filter in the plural ("creatures").
filter-greatest-mana-value = { $count ->
    [one] { $noun } with the greatest mana value among { $among } its controller controls
   *[other] { $noun } with the greatest mana value among { $among } their controllers control
}
filter-commander = { $count ->
    [one] { $noun } that's a commander
   *[other] { $noun } that are commanders
}
filter-with-that-name = { $noun } with that name
filter-of-the-chosen-color = { $noun } of the chosen color
filter-of-the-chosen-type = { $noun } of the chosen type
filter-that-player-controls = { $noun } that player controls
filter-defending-player-controls = { $noun } defending player controls
# After who controls it ("a land you control that you don't own").
filter-you-dont-own = { $noun } that you don't own
filter-you-own = { $noun } you own
filter-opponent-owns = { $noun } an opponent owns
filter-you-control = { $noun } you control
filter-you-dont-control = { $noun } you don't control
# What a filter leaves out ("permanent that isn't a basic land",
# "creatures that aren't creatures you control with flying"); $what is
# one object with its article, or several.
filter-except = { $count ->
    [one] { $noun } that isn't { $what }
   *[other] { $noun } that aren't { $what }
}
# One of several qualities besides its types ("creature card that's a card
# with power 6 or greater or a card with toughness 6 or greater").
filter-that-is = { $count ->
    [one] { $noun } that's { $what }
   *[other] { $noun } that are { $what }
}
# An exception whose quality has no words yet: only said to be there.
filter-except-unsaid = { $noun } (with exceptions)
# Rule 122.1; $counter is a kind of counter ("+1/+1").
filter-with-counters = { $count ->
    [one] { $noun } with a counter on it
   *[other] { $noun } with counters on them
}
filter-with-no-counters = { $count ->
    [one] { $noun } with no counters on it
   *[other] { $noun } with no counters on them
}
filter-with-counter-kind = { $count ->
    [one] { $noun } with { AN($counter) } counter on it
   *[other] { $noun } with { $counter } counters on them
}
# Rule 122.1; $min is the least number of counters of that kind.
filter-with-counters-at-least = { $count ->
    [one] { $noun } with { $min } or more { $counter } counters on it
   *[other] { $noun } with { $min } or more { $counter } counters on them
}
filter-with-no-counter-kind = { $count ->
    [one] { $noun } with no { $counter } counters on it
   *[other] { $noun } with no { $counter } counters on them
}
filter-named = { $noun } named { $name }
filter-not-named = { $noun } not named { $name }
filter-opponent-controls = { $count ->
    [one] { $noun } an opponent controls
   *[other] { $noun } your opponents control
}
filter-in-your-graveyard = { $noun } in your graveyard
filter-in-your-library = { $noun } in your library
filter-in-your-hand = { $noun } in your hand
filter-in-an-opponents-graveyard = { $noun } in an opponent's graveyard
filter-in-an-opponents-library = { $noun } in an opponent's library
filter-in-an-opponents-hand = { $noun } in an opponent's hand
filter-in-that-players-graveyard = { $noun } in that player's graveyard
filter-in-that-players-library = { $noun } in that player's library
filter-in-that-players-hand = { $noun } in that player's hand
filter-in-a-graveyard = { $count ->
    [one] { $noun } in a graveyard
   *[other] { $noun } in graveyards
}
filter-in-a-library = { $count ->
    [one] { $noun } in a library
   *[other] { $noun } in libraries
}
filter-in-a-hand = { $count ->
    [one] { $noun } in a hand
   *[other] { $noun } in hands
}
filter-in-exile = { $noun } in exile
filter-in-the-command-zone = { $noun } in the command zone
filter-outside-the-game = { $noun } from outside the game

## Filters: determiners.

filter-this = this
filter-attached = the attached permanent
filter-another = another { $phrase }
filter-an-untapped = an untapped { $phrase }
filter-another-untapped = another untapped { $phrase }
filter-other = other { $phrase }
# One object, with an indefinite article ("an artifact").
article-a = { AN($phrase) }

## Targets (rule 115).

target-opponent = { $count ->
    [one] opponent
   *[other] opponents
}
target-player = { $count ->
    [one] player
   *[other] players
}
target-any = { $count ->
    [one] any target
   *[other] targets
}
target-player-or-planeswalker = { $count ->
    [one] player or planeswalker
   *[other] players or planeswalkers
}
target-triggered-ability = { $count ->
    [one] triggered ability
   *[other] triggered abilities
}
target-loyalty-ability = { $count ->
    [one] loyalty ability
   *[other] loyalty abilities
}
target-activated-ability = { $count ->
    [one] activated ability
   *[other] activated abilities
}
target-activated-or-triggered-ability = { $count ->
    [one] activated or triggered ability
   *[other] activated or triggered abilities
}
target-of-source = { $noun } of { AN($source) }
target-from-source = { $noun } from { AN($source) } source
target-single-target = { $noun } with a single target
target-with-targets = { $noun } with one or more targets
target-that-targets = { $noun } that targets { $objects }
target-that-targets-player = { $noun } that targets { $player ->
    [you] you
    [opponent] an opponent
   *[other] a player
}
target-that-targets-player-or = { $noun } that targets { $player ->
    [you] you
    [opponent] an opponent
   *[other] a player
} or { $objects }
target-word = target { $what }
target-another = another { $target }
target-other = other { $target }
target-divided-at-most = up to { $amount }
# $amount: what is divided ("3 damage", "X +1/+1 counters"); $how: "asked" in
# a prompt that opens with the verb ("Divide 3 damage among ...").
target-divided-up-to = { $how ->
    [asked] { $amount } among up to { $count } { $target }
    [distributed] { $amount } distributed among up to { $count } { $target }
   *[divided] { $amount } divided among up to { $count } { $target }
}
target-divided-any = { $how ->
    [asked] { $amount } among any number of { $target }
    [distributed] { $amount } distributed among any number of { $target }
   *[divided] { $amount } divided among any number of { $target }
}
target-divided-damage = { $amount } damage
target-divided-prevention = the next { $amount } damage to prevent
target-exactly = exactly { $count } { $target }
target-up-to = up to { $count } { $target }
target-any-number = any number of { $target }
target-up-to-one = up to one { $target }
target-stated-number = the stated number of
target-with-condition = { $spec } ({ $condition })

## What several targets or chosen objects must have together.

together-total-mana-value-at-most = total mana value { $value } or less
together-limited-total-mana-value = limited total mana value
together-total-mana-value-at-least = total mana value { $value } or more
together-total-mana-value-x = total mana value X
together-a-total-mana-value = a total mana value
together-total-power-at-least = total power { $value } or greater
together-total-power-at-most = total power { $value } or less
together-limited-total-power = limited total power
together-share-card-type = sharing a card type
together-share-permanent-type = sharing a permanent type
together-share-creature-type = sharing a creature type
together-share-color = sharing a color
together-share-land-type = sharing a land type
together-same-name = with the same name
together-share-no-card-type = sharing no card type
together-share-no-permanent-type = sharing no permanent type
together-share-no-creature-type = sharing no creature types
together-share-no-color = sharing no color
together-share-no-land-type = sharing no land type
together-share-no-name = with different names
together-different-names = with different names
together-mana-symbols = with { $count } or more { $color } mana symbols
together-card-types = with { $count } or more card types among them
# $what: the descriptions ("a white card and a green card").
together-one-per-description = at most one of each: { $what }
# $what: what the chosen object is, with its article ("a Plains").
together-that-is = that's { $what }
together-at-most = at most { $count }
together-at-most-stated = at most the stated number
together-at-least = at least { $count }
together-at-least-stated = at least the stated number
together-different-powers = with different powers
together-equal-toughness = with equal toughness
together-different-mana-values = with different mana values
together-same-owner = with the same owner
together-same-name-as-different = each with the same name as a different one of those
together-one-per-card-type = at most one for each of those card types, each of that type

## Costs (rule 118). Each is a whole instruction, capitalized; inside a
## phrase the engine lowers its first letter.

cost-tap-symbol = {"{"}T{"}"}
cost-untap-symbol = {"{"}Q{"}"}
cost-sacrifice-this = Sacrifice this
cost-loyalty-plus = +{ $count }
cost-loyalty-minus = −{ $count }
cost-loyalty-zero = 0
cost-loyalty-minus-x = −X
cost-sacrifice = Sacrifice { $what }
cost-sacrifice-count = Sacrifice { $count } { $what }
cost-discard-a-card = Discard a card
cost-discard = Discard { $what }
cost-discard-this = Discard this card
cost-discard-hand = Discard your hand
cost-reveal-hand = Reveal your hand
cost-discard-x = Discard X cards
cost-discard-x-matching = Discard X { $what }
cost-discard-x-at-random = Discard X cards at random
cost-discard-count = Discard { $count } { $what }
cost-discard-count-same-name = Discard { $count } { $what } with the same name
cost-sacrifice-x = Sacrifice X { $what }
cost-discard-a-card-at-random = Discard a card at random
cost-reveal-from-hand = Reveal { $what } from your hand
cost-reveal-this = Reveal this card
cost-reveal-count = Reveal { $count } { $what } from your hand
cost-reveal-count-sharing-a-color = Reveal { $count } { $what } from your hand that share a color
cost-reveal-chosen-creature-type = Reveal the creature type you chose
cost-reveal-chosen-player = Reveal the player you chose
cost-remove-counters = Remove { $counters } from this
cost-put-counters = Put { $counters } on this
cost-exile-this = Exile this
cost-exile-this-from-hand = Exile this card from your hand
cost-return-this = Return this to its owner's hand
cost-put-this-on-bottom = Put this on the bottom of its owner's library
cost-exile-top = { $count ->
    [one] Exile the top card of your library
   *[other] Exile the top { $count } cards of your library
}
cost-mill = { $count ->
    [one] Mill a card
   *[other] Mill { $count } cards
}
cost-roll-die = Roll a d{ $sides }
cost-opponent-gains-life = Have an opponent gain { $count } life
cost-unattach = Unattach { $what }
cost-tap-an-untapped = Tap { $what }
cost-tap-untapped = Tap { $count } untapped { $what }
cost-tap-untapped-sharing-a-creature-type = Tap { $count } untapped { $what } that share a creature type
cost-tap-any-number = Tap any number of untapped { $what }
cost-tap-total-power = Tap any number of untapped { $what } with total power { $power } or greater
cost-tap-or-pay = Tap { $what } or pay { $mana }
cost-return = Return { $what } to its owner's hand
cost-return-x = Return X { $what } to their owner's hand
cost-return-count = Return { $count } { $what } to their owner's hand
cost-put-into-graveyard = Put { $what } into its owner's graveyard
cost-put-into-graveyard-count = Put { $count } { $what } into their owners' graveyards
cost-put-on-top = Put { $what } on top of its owner's library
cost-put-on-top-count = Put { $count } { $what } on top of their owners' libraries
cost-put-on-bottom = Put { $what } on the bottom of its owner's library
cost-put-on-bottom-count = Put { $count } { $what } on the bottom of their owners' libraries
cost-exile = Exile { $what }
cost-exile-count = Exile { $count } { $what }
cost-crew = Crew { $count }
cost-saddle = Saddle { $count }
cost-waterbend = Waterbend { $mana }
cost-pay-life = Pay { $count } life
cost-pay-mana = Pay { $mana }
cost-pay-x-life = Pay X life
# $energy: energy symbols ("{E}{E}").
cost-pay-energy = Pay { $energy }
cost-pay-x-energy = Pay X {"{"}E{"}"}
cost-pay-energy-its-mana-value = Pay {"{"}E{"}"} equal to its mana value
cost-pay-energy-amount = Pay {"{"}E{"}"}
cost-blight = Blight { $count }
cost-exert-this = Exert this
cost-forage = Forage
cost-forage-or-pay = Forage or pay { $mana }
cost-collect-evidence = Collect evidence { $amount }
cost-untap-a-tapped = Untap a tapped { $what }
cost-untap-tapped = Untap { $count } tapped { $what }
# The kinds of cost described by name only.
cost-remove-counters-from = Remove counters
cost-remove-x-counters = Remove X counters
cost-tap-x = Tap X untapped permanents
cost-sacrifice-or-pay = Sacrifice or pay
cost-exile-or-pay = Exile or pay
cost-may-tap-creatures-for-mana = Tap creatures for mana
cost-pay-life-amount = Pay life
cost-sacrifice-all = Sacrifice all
cost-behold-or-pay = Behold or pay
cost-behold = Behold
cost-exile-any-number = Exile any number
cost-sacrifice-any-number = Sacrifice any number
cost-choose-object = Choose an object
cost-choose-creature-type = Choose a creature type
cost-blight-x = Blight X
cost-choose-number = Choose a number between { $min } and { $max }
cost-discard-or-pay = Discard or pay
cost-life-or-pay = Pay life or mana
cost-discard-or-life = Discard or pay life
cost-sacrifice-or-discard = Sacrifice or discard
cost-blight-or-pay = Blight or pay

## Costs paid as an effect resolves ("Pay 2 life", rule 117.12).

resolution-pay-mana = Pay { $mana }
resolution-pay-life = Pay { $life } life
resolution-pay-mana-and-life = Pay { $mana } and { $life } life
resolution-pay-some-life = Pay life
resolution-waterbend = Waterbend { $mana }
resolution-discard = { $count ->
    [one] Discard a card
   *[other] Discard { $count } cards
}
resolution-discard-at-random = { $count ->
    [one] Discard a card at random
   *[other] Discard { $count } cards at random
}
resolution-poison = Get { $count } poison { $count ->
    [one] counter
   *[other] counters
}
resolution-sacrifice = Sacrifice { $what }
resolution-sacrifice-several = Sacrifice { $count } × { $what }
resolution-sacrifice-or-discard = Sacrifice { $sacrifice } or discard { $discard }
resolution-behold = Behold { $what }
resolution-pay-mana-any = Pay mana
resolution-times = { $cost }, once for each
resolution-pay-any-amount-of = Pay any amount of { $mana } (only { $mana } mana)
resolution-pay-any-number-of-times = Pay { $mana } any number of times
# $energy: energy symbols ("{E}{E}").
resolution-pay-energy = Pay { $energy }
resolution-pay-some-energy = Pay energy
resolution-pay-any-amount-of-energy = Pay any amount of energy
resolution-pay-any-amount-of-life = Pay any amount of life
resolution-pay-mana-cost = Pay its mana cost
resolution-pay-mana-cost-reduced = Pay its mana cost reduced by { $mana }
resolution-discard-matching = Discard { $what }
resolution-exile-from-graveyard = { $count ->
    [one] Exile a card from your graveyard
   *[other] Exile { $count } cards from your graveyard
}
resolution-pay-and-exile-from-graveyard = { $count ->
    [one] Pay { $mana } and exile a card from your graveyard
   *[other] Pay { $mana } and exile { $count } cards from your graveyard
}
resolution-pay-and-sacrifice = Pay { $mana } and sacrifice { $what }
# Rule 701.61a.
resolution-forage = Forage (exile three cards from your graveyard or sacrifice a Food)
# Rule 701.59a.
resolution-collect-evidence = Collect evidence { $amount }
resolution-exile-and-collect-evidence = Exile it and collect evidence { $amount }
resolution-either = { $first } or { $second }
resolution-both = { $first } and { $second }

## Counters (rule 122).

counter-devotion = devotion
counter-plus-one = +1/+1
counter-minus-one = -1/-1
counter-loyalty = loyalty

## Named counter kinds (rule 122.1), by name: counter-<name> ("+" as
## "plus", "-" as "minus", other punctuation as "-").

counter-minus0-minus1 = -0/-1
counter-minus0-minus2 = -0/-2
counter-plus0-plus1 = +0/+1
counter-plus1-plus0 = +1/+0
counter-plus2-plus2 = +2/+2
counter-minus2-minus1 = -2/-1
counter-plus2-plus0 = +2/+0
counter-plus1-plus2 = +1/+2
counter-plus0-plus2 = +0/+2
counter-minus2-minus2 = -2/-2
counter-minus1-minus0 = -1/-0
counter-death = death
counter-shell = shell
counter-echo = echo
counter-fungus = fungus
counter-rust = rust
counter-vortex = vortex
counter-awakening = awakening
counter-bait = bait
counter-fury = fury
counter-fuse = fuse
counter-blaze = blaze
counter-bribery = bribery
counter-brick = brick
counter-blight = blight
counter-blood = blood
counter-bloodstain = bloodstain
counter-book = book
counter-bore = bore
counter-carrion = carrion
counter-charge = charge
counter-credit = credit
counter-cube = cube
counter-fade = fade
counter-filibuster = filibuster
counter-gem = gem
counter-glyph = glyph
counter-matrix = matrix
counter-muster = muster
counter-pin = pin
counter-pupa = pupa
counter-ritual = ritual
counter-scream = scream
counter-sleep = sleep
counter-tide = tide
counter-theft = theft
counter-takeover = takeover
counter-valor = valor
counter-foreshadow = foreshadow
counter-bounty = bounty
counter-cage = cage
counter-enlightened = enlightened
counter-chorus = chorus
counter-coin = coin
counter-conqueror = conqueror
counter-corpse = corpse
counter-deathtouch = deathtouch
counter-decayed = decayed
counter-hope = hope
counter-burden = burden
counter-influence = influence
counter-ribbon = ribbon
counter-shadow = shadow
counter-depletion = depletion
counter-defense = defense
counter-divinity = divinity
counter-doom = doom
counter-double-strike = double strike
counter-dread = dread
counter-dream = dream
counter-duty = duty
counter-ember = ember
counter-eon = eon
counter-everything = everything
counter-fate = fate
counter-feather = feather
counter-fellowship = fellowship
counter-fetch = fetch
counter-film = film
counter-finality = finality
counter-fire = fire
counter-first-strike = first strike
counter-flame = flame
counter-flood = flood
counter-flying = flying
counter-ghostform = ghostform
counter-gold = gold
counter-growth = growth
counter-haste = haste
counter-hatching = hatching
counter-healing = healing
counter-hexproof = hexproof
counter-hexproof-from-white = hexproof from white
counter-hexproof-from-blue = hexproof from blue
counter-hexproof-from-black = hexproof from black
counter-hexproof-from-red = hexproof from red
counter-hexproof-from-green = hexproof from green
counter-hexproof-from-monocolored = hexproof from monocolored
counter-hexproof-from-multicolored = hexproof from multicolored
counter-hexproof-from-artifacts = hexproof from artifacts
counter-hexproof-from-battles = hexproof from battles
counter-hexproof-from-creatures = hexproof from creatures
counter-hexproof-from-enchantments = hexproof from enchantments
counter-hexproof-from-instants = hexproof from instants
counter-hexproof-from-lands = hexproof from lands
counter-hexproof-from-planeswalkers = hexproof from planeswalkers
counter-hexproof-from-sorceries = hexproof from sorceries
counter-hone = hone
counter-hoofprint = hoofprint
counter-hour = hour
counter-hourglass = hourglass
counter-ice = ice
counter-hunger = hunger
counter-impostor = impostor
counter-incarnation = incarnation
counter-incubation = incubation
counter-indestructible = indestructible
counter-ingenuity = ingenuity
counter-intervention = intervention
counter-invasion = invasion
counter-invitation = invitation
counter-javelin = javelin
counter-judgment = judgment
counter-ki = ki
counter-knowledge = knowledge
counter-landmark = landmark
counter-level = level
counter-lifelink = lifelink
counter-loot = loot
counter-lore = lore
counter-luck = luck
counter-manifestation = manifestation
counter-mannequin = mannequin
counter-menace = menace
counter-mining = mining
counter-nest = nest
counter-net = net
counter-night = night
counter-oil = oil
counter-isolation = isolation
counter-crystal = crystal
counter-bloodline = bloodline
counter-croak = croak
counter-harmony = harmony
counter-suspect = suspect
counter-omen = omen
counter-page = page
counter-rope = rope
counter-experience = experience
counter-palliation = palliation
counter-peace = peace
counter-petrification = petrification
counter-phylactery = phylactery
counter-phyresis = phyresis
counter-plague = plague
counter-plan = plan
counter-plot = plot
counter-point = point
counter-poison = poison
counter-energy = energy
counter-rad = rad
counter-blessing = blessing
counter-contract = contract
counter-odor = odor
counter-discovery = discovery
counter-kick = kick
counter-contested = contested
counter-story = story
counter-possession = possession
counter-pressure = pressure
counter-prey = prey
counter-promotion = promotion
counter-hit = hit
counter-age = age
counter-aim = aim
counter-arrowhead = arrowhead
counter-silver = silver
counter-egg = egg
counter-mire = mire
counter-collection = collection
counter-quest = quest
counter-rally = rally
counter-reach = reach
counter-refine = refine
counter-rejection = rejection
counter-rev = rev
counter-revival = revival
counter-shield = shield
counter-sin = sin
counter-skewer = skewer
counter-slime = slime
counter-soul = soul
counter-saurian = saurian
counter-stash = stash
counter-storage = storage
counter-strife = strife
counter-eyeball = eyeball
counter-exalted = exalted
counter-study = study
counter-spite = spite
counter-spore = spore
counter-stun = stun
counter-supply = supply
counter-task = task
counter-time = time
counter-tower = tower
counter-trample = trample
counter-training = training
counter-trap = trap
counter-unity = unity
counter-velocity = velocity
counter-unlock = unlock
counter-verse = verse
counter-aegis = aegis
counter-arrow = arrow
counter-infection = infection
counter-petal = petal
counter-soot = soot
counter-vigilance = vigilance
counter-vitality = vitality
counter-void = void
counter-acorn = acorn
counter-corruption = corruption
counter-hatchling = hatchling
counter-voyage = voyage
counter-despair = despair
counter-descent = descent
counter-winch = winch
counter-wind = wind
counter-wish = wish
counter-treasure = treasure
counter-elixir = elixir
counter-pain = pain
counter-magnet = magnet
counter-memory = memory
counter-intel = intel
counter-reprieve = reprieve
counter-feeding = feeding
# "a +1/+1 counter", "2 charge counters"; $counter is the kind's name.
counters = { $count ->
    [one] { AN($counter) } counter
   *[other] { $count } { $counter } counters
}

## Abilities, by their keyword or kind ("Kicker {2}{R}").

# A keyword ability's cost when it's the card's mana cost ("Flashback equal
# to its mana cost").
keyword-cost-its-mana-cost = equal to its mana cost
keyword-cost-its-mana-cost-less = equal to its mana cost reduced by {"{"}{ $count }{"}"}
keyword-cost-its-mana-value = {"{"}X{"}"}, where X is its mana value
ability-kicker = Kicker { $cost }
ability-kicker-costs = Kicker—{ $costs }
ability-multikicker = Multikicker { $cost }
ability-buyback = Buyback { $costs }
ability-splice = Splice onto { $onto } { $costs }
ability-spliced = { $card } spliced onto it
ability-entwine = Entwine { $costs }
ability-offering = { $quality } offering
ability-replicate = Replicate { $cost }
ability-repeatable-additional-cost = As an additional cost to cast this spell, you may pay { $cost } any number of times.
# $costs: the costs.
ability-squad = Squad { $costs }
ability-replicate-costs = Replicate—{ $costs }
ability-replicate-its-mana-cost = Replicate (the replicate cost is equal to its mana cost)
ability-offspring = Offspring { $cost }
ability-flashback = Flashback { $cost }
ability-miracle = Miracle { $cost }
ability-madness = Madness { $cost }
ability-warp = Warp { $cost }
ability-warp-with = Warp—{ $cost }, { $costs }
ability-blitz = Blitz { $cost }
ability-blitz-with = Blitz—{ $cost }, { $costs }
ability-freerunning = Freerunning { $cost }
ability-freerunning-with = Freerunning—{ $costs }
ability-dash = Dash { $cost }
ability-mayhem = Mayhem { $cost }
ability-mayhem-plain = Mayhem
ability-harmonize = Harmonize { $cost }
ability-emerge = Emerge { $cost }
ability-escalate = Escalate—{ $costs }
ability-beam-me-up = Beam me up { $cost }
ability-escape = Escape—{ $cost }, { $costs }
ability-disturb = Disturb { $cost }
ability-more-than-meets-the-eye = More Than Meets the Eye { $cost }
ability-cleave = Cleave { $cost }
ability-overload = Overload { $cost }
ability-foretell = Foretell { $cost }
ability-suspend = Suspend { $count }—{ $cost }
ability-suspend-gained = Suspend
ability-companion = Companion
ability-equip = Equip { $cost }
ability-equip-plain = Equip
ability-equip-planeswalker = Equip planeswalker { $cost }
ability-equip-quality = Equip { $what } { $cost }
ability-typecycling = { $kind }cycling { $cost }
ability-cycling = Cycling { $cost }
ability-cycling-with = Cycling—{ $other }
ability-station = Station
ability-reconfigure = Reconfigure { $cost }
ability-reconfigure-with = Reconfigure—{ $costs }
ability-embalm = Embalm { $cost }
ability-encore = Encore { $cost }
ability-eternalize = Eternalize { $cost }
ability-eternalize-with = Eternalize—{ $cost }, { $other }
ability-unearth = Unearth { $cost }
ability-unearth-with = Unearth—{ $costs }
ability-scavenge = Scavenge { $cost }
ability-ninjutsu = Ninjutsu { $cost }
ability-commander-ninjutsu = Commander ninjutsu { $cost }
ability-impending = Impending { $count }—{ $cost }
ability-bestow = Bestow { $cost }
ability-bestow-with = Bestow—{ $costs }
ability-mutate = Mutate { $cost }
ability-teamwork = Teamwork { $count }
ability-toxic = Toxic { $count }
# $land: the kind of land walked, as a filter (rule 702.14a: "nonbasic land").
ability-landwalk = { $land }walk
ability-bands-with-other = bands with other { $what }
ability-enchant = Enchant { $what }
ability-enchant-player = Enchant player
ability-costs-effect = { $costs }: { $effect }
# A mana ability with no oracle text, as a sentence ("{T}: Add {G}.").
ability-mana-costs-effect = { $costs }: { $effect }.
ability-triggered = Triggered ability: { $effect }
ability-static = Static ability
ability-spell-modes = Choose — { $modes }
ability-mode-sep = { $first } / { $rest }
ability-additional-cost = Additional cost
ability-flashback-additional-cost = Flashback
ability-affinity = Affinity
ability-costs-less = Costs less
# $quality: "white", "artifacts".
ability-hexproof-from = Hexproof from { $quality }
ability-hexproof-from-unsaid = Hexproof from some sources
ability-hexproof-from-abilities = Hexproof from activated and triggered abilities
ability-costs-less-by = Costs less
ability-costs-more-by = Costs more
ability-costs-less-mana = Costs less
ability-costs-more-mana = Costs more
ability-alternative-cost = Alternative cost
ability-flash-if-paying = Flash
ability-spend-only-color-on-x = Spend only colored mana on X
ability-spend-only-mana-from = Spend only mana produced by { $sources } to cast this spell
ability-cant-spend-mana = You can't spend mana to cast this spell
ability-protection-from = Protection from { $quality }
ability-protection-from-unsaid = Protection
# What protection or hexproof is from: "red and from blue".
quality-and-from = { $first } and from { $rest }
quality-everything = everything
quality-multicolored = multicolored
quality-monocolored = monocolored
ability-protection-keeping-auras = Protection
ability-cast-from-graveyard-with-costs = Cast from your graveyard
ability-cast-from-graveyard-if = Cast from your graveyard
ability-cast-from-exile = Cast from exile
ability-cast-from-command-zone = Cast from the command zone
ability-flash-if = Flash
ability-cast-only = Cast only
ability-plot = Plot
ability-cast-from-graveyard-using = Cast from your graveyard
ability-equip-costs-less = Equip costs less
ability-casualty = Casualty
ability-casualty-x = Casualty X
ability-conspire = Conspire
ability-sneak = Sneak
ability-optional-additional-cost = Optional additional cost
ability-web-slinging = Web-slinging
ability-gift = Gift
ability-evoke = Evoke
ability-morph = Morph
ability-disguise = Disguise
ability-disguise-costs-less = Disguise costs less

## Mana (rule 106).

mana-any-color = mana of any color
mana-one-of-any-color = one mana of any color
mana-any-one-color = { $count } mana of any one color
mana-or = { $first } or { $second }
mana-times = { $count } × { $mana }
mana-any-combination = mana in any combination of colors
mana-some = mana
# A mana pool with no mana in it.
mana-pool-empty = (empty)

## Effects in a few words, for labels with no oracle text to show.

effect-nothing = nothing
effect-then = { $first }, then { $then }
effect-if-able = if able, { $effect }
effect-you-may = you may { $effect }
effect-repeat-process = repeat this process: { $effect }
effect-keep-won-flip = keep the flip you won
effect-keep-lost-flip = keep the flip you lost
effect-keep-heads = keep the coin that came up heads
effect-keep-tails = keep the coin that came up tails
effect-guess-yes = guess that it is so
effect-guess-no = guess that it isn't so
effect-guess-kind = guess that it is { $kind }
effect-guess-not-kind = guess that it isn't { $kind }
effect-copy-a-card = copy a card
effect-may-cast = { $player } may cast { $what }
effect-may-cast-free = { $player } may cast { $what } without paying its mana cost
effect-choose = choose: { $options }
effect-choose-direction = choose left or right
effect-direction-left = left
effect-direction-right = right
effect-or = { $first } or { $second }
effect-deal-damage = deal { $amount } damage to { $to }
effect-the-target = the target
effect-each = each { $what }
effect-it = it
effect-gain-life-you = gain { $amount } life
effect-gain-life = { $player } gains { $amount } life
effect-lose-life-you = lose { $amount } life
effect-lose-life = { $player } loses { $amount } life
effect-draw-you = draw { $cards }
effect-draw = { $player } draws { $cards }
effect-discard-you = discard { $cards }
effect-discard = { $player } discards { $cards }
effect-discard-hand-you = discard your hand
effect-discard-hand = { $player } discards their hand
effect-mill-you = mill { $cards }
effect-mill = { $player } mills { $cards }
effect-cards = { $count ->
    [one] a card
   *[other] { $count } cards
}
effect-fateseal = fateseal { $amount }
effect-scry = scry { $amount }
effect-roll-die = roll a d{ $sides }
effect-roll-dice = roll { $count } d{ $sides }
# One of the results of the dice just rolled, chosen for what follows; $other is the result left.
effect-keep-result = choose { $that } (the other result is { $other })
effect-roll-again = roll again
effect-reroll-stored-results = reroll any number of stored results
effect-venture = venture into the dungeon
effect-venture-into-undercity = venture into Undercity
effect-become-monarch-you = you become the monarch
effect-become-monarch = { $player } becomes the monarch
effect-take-initiative-you = you take the initiative
effect-take-initiative = { $player } takes the initiative
effect-surveil = surveil { $amount }
effect-adapt = adapt { $amount }
effect-next-adapt-ignores-counters = the next time { $what } adapts this turn, it adapts as though it had no +1/+1 counters on it
effect-destroy = destroy { $what }
effect-exile = exile { $what }
effect-warp-exile = exile { $what }, and its owner may cast it from exile on a later turn
effect-sacrifice-you = sacrifice { $what }
effect-sacrifice = { $player } sacrifices { $what }
effect-controller-sacrifices = its controller sacrifices { $what }
effect-tap = tap { $what }
effect-untap = untap { $what }
effect-tap-and-untap = simultaneously tap { $tapped } and untap { $untapped }
effect-put-into-command-zone = put { $what } into the command zone
effect-return-to-hand = return { $what } to its owner's hand
effect-learn = learn
effect-put-onto-battlefield-what = put { $what } onto the battlefield
effect-turn-face-up = turn { $what } face up
effect-turn-face-down = turn { $what } face down
effect-transform = transform { $what }
effect-convert = convert { $what }
effect-flip = flip { $what }
effect-return-flipped = return { $what } to the battlefield flipped
effect-meld = exile this and { $what }, then meld them
effect-meld-tapped = exile this and { $what }, then meld them (tapped)
effect-counter = counter the target
effect-vote-again = vote an additional time
effect-counter-to-library-top = counter the target and put it on top of its owner's library
effect-counter-to-library-bottom = counter the target and put it on the bottom of its owner's library
effect-pump = { $what } gets { $power }/{ $toughness } until end of turn
effect-gets = { $what } gets { $power }/{ $toughness }
effect-gains = { $what } gains { $ability }
effect-cant-block = { $what } can't block
effect-cant-be-blocked = { $what } can't be blocked
effect-cant-be-blocked-by = { $what } can't be blocked by { $blockers }
effect-changes = { $what } changes
effect-until-end-of-turn = { $effect } until end of turn
# A permanent becoming something else ("target loses all abilities and
# becomes a blue Frog creature"); $loses is yes when it loses all abilities.
effect-becomes = { $what } { $loses ->
    [yes] loses all abilities and becomes { $kind }
   *[no] becomes { $kind }
}
effect-with-base-pt = { $kind } with base power and toughness { $power }/{ $toughness }
effect-loses-all-abilities = { $what } loses all abilities
effect-put-counters = put { $counters } on { $what }
effect-remove-counters = remove { $counters } from { $what }
effect-tokens = { $count ->
    [one] { AN($token) } token
   *[other] { $count } { $token } tokens
}
effect-create = create { $tokens }
effect-create-attached = create { $tokens } attached to { $what }
effect-add = add { $mana }
effect-player-adds = { $player } adds { $mana }
effect-search = search your library for { $what }
effect-search-then = search your library for { $what }, { $then }
effect-search-shuffle = search your library for { $what }, then shuffle
effect-search-then-shuffle = search your library for { $what }, { $then }, then shuffle
effect-search-up-to = up to { $count } { $what }
effect-put-into-hand = { $count ->
    [one] put it into your hand
   *[other] put them into your hand
}
effect-put-onto-battlefield = { $count ->
    [one] put it onto the battlefield
   *[other] put them onto the battlefield
}
effect-put-onto-battlefield-tapped = { $count ->
    [one] put it onto the battlefield tapped
   *[other] put them onto the battlefield tapped
}
effect-put-into-graveyard = { $count ->
    [one] put it into your graveyard
   *[other] put them into your graveyard
}
effect-exile-it = { $count ->
    [one] exile it
   *[other] exile them
}
effect-put-on-top = { $count ->
    [one] put it on top
   *[other] put them on top
}
# An effect described by nothing more specific.
effect-other = do what the card says
effect-this = this
effect-target = target

## Players, as an effect names them.

player-ref-you = you
player-ref-target = target player
player-ref-each-opponent = each opponent
player-ref-each-player = each player
player-ref-defending = defending player
player-ref-that-player = that player

## "Your choice of" options.

option-search = Search { $zones }
option-nothing = Nothing
option-copy-card = Copy { $card }
option-unlock-door = Unlock { $door }
option-lock-door = Lock { $door }

## Zones.

zones-your-library = your library
zones-your-graveyard = your graveyard
zones-your-hand = your hand
zones-your-hand-and-graveyard = your hand and graveyard
zones-their-library = their library
zones-their-graveyard = their graveyard
zones-their-permanents = the permanents they control
zones-moved = the cards moved this way
zones-top-of-library = the top { $count } cards of the library
zones-top-of-your-library = the top cards of your library
zones-outside-the-game = outside the game
zones-and = { $first } and { $last }
# A zone as a log line names it.
zone-library = { $player }'s library
zone-hand = { $player }'s hand
zone-graveyard = { $player }'s graveyard
zone-battlefield = the battlefield
zone-stack = the stack
zone-exile = exile
zone-command = the command zone
zone-phased-out = phased out
zone-outside = outside the game

## Choices answered by option number ("option 0, 2 or 3").

options-none = no option
options-one = option { $option }
options-several = options { $options }

## A target as the words name one that wasn't chosen.

target-none = no target

## A pending decision, named in a message ("P0 to declare attackers").

decision-named = { $player } to { $what }
decision-named-mulligan = keep their hand or mulligan
decision-named-put-on-bottom = put { $cards } from their hand on the bottom of their library
decision-named-declare-attackers = declare attackers
decision-named-choose-attackers = choose which creatures attack
decision-named-divide-blockers = divide creatures into piles
decision-named-declare-blockers = declare blockers
decision-named-assign-combat-damage = assign combat damage
decision-named-discard = discard { $cards }
decision-named-legend-rule = choose which { $name } to keep
decision-named-choose-whether = choose whether to: { $what }
decision-named-choose = choose an option
decision-named-trigger-targets = choose targets for the ability of { $source }
decision-named-spell-targets = choose targets for { $spell }
decision-named-trigger-mode = choose a mode for the ability of { $source }
decision-named-enter-number = choose a number from { $min } to { $max } for a permanent entering
decision-named-enter-number-at-least = choose a number, { $min } or more, for a permanent entering
decision-named-enter-choice = make a choice for a permanent entering
decision-named-enter-as-copy = choose what a permanent enters as a copy of
decision-named-may-skip-step = choose whether to skip the { $step }
decision-named-untap-step = choose which permanents untap
decision-named-may-skip-turn = choose whether to skip their turn
decision-named-enter-choose-object = choose an object for a permanent entering
decision-named-enter-exiling = choose cards to exile as a permanent enters
decision-named-enter-sacrificing = choose permanents to sacrifice as one enters
decision-named-enter-revealing = choose cards to reveal as a permanent enters
decision-named-enter-only-if = choose what to sacrifice, discard or exile for a permanent to enter
decision-named-choose-player = choose a player
decision-named-choose-enchanted = choose what an Aura enchants
decision-named-miracle = choose whether to reveal a card for miracle
decision-named-reveal-drawn = choose whether to reveal the card they drew
decision-named-choose-spell-mode = choose a spell's mode
decision-named-assist = help pay for a spell
decision-named-pay-assisted = pay the rest of a spell's cost
decision-named-choose-mana-for-chosen-player = choose the mana another player's ability adds for you
decision-named-dice-rolled = choose what to do with the dice rolled
decision-named-choose-sector = choose a sector for a creature
decision-named-choose-target-of-opponents-choice = choose a target for an opponent's spell or ability
decision-named-opening-hand = choose cards to begin the game with
decision-named-prevention-shield = choose which damage a prevention shield prevents
decision-named-shield-recipients = choose which players' and permanents' damage a shield applies to
decision-named-optional-replacement = choose whether to apply a replacement to { $card }
decision-named-order-library-cards = order the cards going into their library
decision-named-order-graveyard-cards = order the cards put into their graveyard
decision-named-prevention-division = choose how a prevention effect's amount is divided among the damage
decision-named-optional-redirection = choose whether damage is dealt to another recipient
decision-named-optional-prevention = choose whether to prevent damage
cost-mana-cost-of = Pay the mana cost of { $what }
cost-exile-paying-its-mana-cost = Exile { $what } and pay its mana cost
counter-mine = mine
counter-shred = shred
counter-delay = delay
counter-currency = currency
counter-music = music
counter-ore = ore
counter-paralyzation = paralyzation
counter-polyp = polyp
counter-sleight = sleight
counter-slumber = slumber
counter-wage = wage
counter-ingredient = ingredient
counter-component = component
counter-necrodermis = necrodermis
counter-brain = brain
counter-cell = cell
counter-vow = vow
