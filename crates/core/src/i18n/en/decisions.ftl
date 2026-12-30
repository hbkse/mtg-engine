# Pending decisions: what is decided and the labels of its options
# (queries/decision_words.rs, queries::pending_description, choice_labels).
#
# The words address the player deciding: "you" is that player. Values
# named $permanent, $card, $creature, $spell, $aura, $source are a card's
# name (or, when the reader can't see it, one of the decision-fallback-
# messages). $player is a player in words (player-you,
# player-your-opponent, or a name); $whose is the same as a possessive
# (decision-whose-*). $cards are counted nouns
# (decision-count-*).

## Counted nouns, inside a decision's text.

decision-count-cards = { $count ->
    [one] a card
   *[other] { $count } cards
}
# What a spell or ability says to choose, by its number, for a decision to
# say ("2 creatures", "3 basic land cards"); one alone is article-a.
decision-count-wanted = { $count } { $what }
# After "up to": "one creature".
decision-count-one = one { $what }
decision-count-any-number = any number of { $what }
decision-count-range = { $min } to { $max } { $what }
# "up to 2 cards" in a range of cards to choose.
decision-count-up-to = up to { $cards }
# Chosen objects with a requirement on them together: "2 cards with total
# mana value 6 or less" ($requirement is a together- message of describe).
decision-objects-with = { $objects } with { $requirement }
# "2 cards with different names", "cards that share a color".
decision-objects-that = { $objects } { $requirement }

## The decision's source or a named object, when the reader can't see it.

decision-fallback-creature = the creature
decision-fallback-object = an object
decision-fallback-card = a card
decision-fallback-the-card = the card
decision-fallback-permanent = a permanent
decision-fallback-the-permanent = the permanent
decision-fallback-aura = the Aura
decision-fallback-spell = the spell
decision-fallback-copy = the copy
decision-fallback-source = the source

## Players.

# A player named by their name ($name, as the game knows them).
decision-player-named = { $name }
decision-whose-you = your
decision-whose-player = { $player }'s

## Turn structure and game rules.

decision-mulligan = Keep your hand or take a mulligan
decision-put-on-bottom = Put { $cards } from your hand on the bottom of your library
decision-put-on-bottom-detail = You kept your hand after taking a mulligan.
decision-declare-attackers = Declare attackers
decision-choose-attackers = Choose which creatures attack
decision-divide-blockers = Divide any number of your creatures into piles, one for each attacker
decision-divide-blockers-detail = Block as usual to make the piles. Each pile is then assigned to an attacker at random.
decision-declare-blockers = Declare blockers
# Rule 509.1: an effect has this player choose how $player's creatures block (the possessive form, e.g. "your opponent's").
decision-declare-blockers-for = Declare blockers for { $player } creatures
decision-declare-blockers-for-detail = Their creatures block as you choose; the blocks must still be legal.
# Rules 509.1d-f: $player chose blocks for your creatures that have a cost to block.
decision-pay-cost-to-block = Pay the cost to block, or refuse
decision-pay-cost-to-block-detail = { $player } chose these blocks for your creatures. Declare the same blocks with a payment to pay their cost, or no blockers to refuse; then { $player } chooses again.
# $amount: the damage; $creature: the attacking creature.
decision-assign-combat-damage = Assign { $creature }'s { $amount } combat damage
decision-assign-combat-damage-detail = Divide it among the creatures it's in combat with.
# $trample: the player or planeswalker trample lets damage go to.
decision-assign-combat-damage-detail-trample = Divide it among the creatures it's in combat with; once each has lethal damage, the rest may be assigned to { $trample } (trample).
# $unblocked: what it may assign all its damage to as though unblocked.
decision-assign-combat-damage-detail-unblocked = Divide it among the creatures it's in combat with, or assign all of it to { $unblocked } as though it weren't blocked.
decision-assign-combat-damage-detail-trample-unblocked = Divide it among the creatures it's in combat with; once each has lethal damage, the rest may be assigned to { $trample } (trample), or assign all of it to { $unblocked } as though it weren't blocked.
# $player: the defending player.
decision-assign-combat-damage-detail-divided = Divide it as you choose among { $player } and any number of creatures they control, or assign it as usual.
# $defender: what it is attacking, a player or planeswalker.
decision-assign-combat-damage-detail-one-creature = Assign all of it to { $defender }, or all of it to one creature the defending player controls.
# $planeswalker: what it attacks; $loyalty: the damage that must be assigned to it first; $player: its controller.
decision-assign-combat-damage-detail-unblocked-over-planeswalker = Once { $planeswalker } is assigned { $loyalty }, the rest may be assigned to { $player } (trample over planeswalkers).
# $detail: one of the messages above, a sentence.
decision-assign-combat-damage-detail-over-planeswalker = { $detail } Once { $planeswalker } is assigned { $loyalty } too, the rest may be assigned to { $player } (trample over planeswalkers).
# $detail: one of the messages above, a sentence.
decision-assign-combat-damage-detail-banding = { $detail } You assign it because of banding.
# $creature: an attacking creature whose damage another player assigns, but that its controller may assign in a way of its own.
decision-assign-damage-yourself = Assign { $creature }'s combat damage yourself, as its ability allows?
# $player: who assigns it otherwise.
decision-assign-damage-yourself-detail = Otherwise { $player } { $player ->
    [you] assign
   *[other] assigns
} it.
decision-discard = Discard { $cards }
decision-discard-up-to = Discard up to { $cards }
decision-discard-hand-size = Your hand is larger than its maximum hand size.
# $name: the legendary permanents' name.
decision-legend-rule = Choose which { $name } to keep
decision-legend-rule-detail = The legend rule puts the others into their owner's graveyard.
# Short notes under each of the permanents to choose from, which look the
# same: what each one was before this came up. $name: what it became.
decision-note-was-there = Already on the battlefield
decision-note-just-entered = Just entered
decision-note-just-gained-control = You just gained control of it
decision-note-just-became = Just became { $name }
# $note: one of the notes above.
decision-note-tapped = { $note }, tapped
decision-trigger-targets = Choose targets for the ability of { $source }
decision-spell-targets = Choose targets for { $spell }
decision-trigger-mode = Choose a mode for the ability of { $source }
decision-label-no-more-modes = No more modes
decision-look-at-hand-first = Look at your opponent's hand first.
# $what in the messages below: what to choose, as its text has it ("a
# creature", "2 lands you control", "creature cards in your graveyard").
decision-enter-as-copy = Choose { $what } for { $permanent } to enter as a copy of
decision-enter-as-copy-detail = You may choose nothing; then it enters as itself.
decision-face-up-as-copy = Choose { $what } for { $permanent } to become a copy of as it's turned face up
decision-face-up-as-copy-detail = You may choose nothing; then it stays itself.
# $step: the step or phase (step- messages of turn).
decision-may-skip-step = Choose whether to skip your { $step }
decision-may-skip-turn = Choose whether to skip your turn
decision-label-skip-it = Skip it
decision-label-dont-skip-it = Don't skip it
decision-untap-step = Choose which permanents untap
decision-untap-step-limit = An effect lets you untap no more than { $count ->
    [one] 1 permanent
   *[other] { $count } permanents
} of them.
decision-enter-choose-object = Choose { $what } for { $permanent } as it enters
decision-attach-choose-object = Choose { $what } for { $permanent } as it becomes attached
decision-enter-choose-any-number = Choose any number of { $what } for { $permanent } as it enters
decision-enter-choose-object-optional = You may choose none.
decision-enter-exiling = Choose { $what } to exile as { $permanent } enters
decision-enter-exiling-up-to = Up to { $count }, or none.
decision-enter-exiling-any = Any number, or none.
decision-enter-exiling-at-least = { $count ->
    [one] At least one.
   *[other] At least { $count }.
}
decision-enter-sacrificing = Choose { $what } to sacrifice as { $permanent } enters
decision-enter-sacrificing-detail = Any number, or none.
decision-enter-revealing = Choose cards that share a creature type with { $permanent } to reveal as it enters
decision-enter-revealing-detail = Any number, or none.
decision-enter-only-if-sacrifice = Choose { $what } to sacrifice for { $permanent } to enter
decision-enter-only-if-discard = Choose { $what } to discard for { $permanent } to enter
decision-enter-only-if-exile = Choose { $what } in your graveyard to exile for { $permanent } to enter
decision-enter-only-if-optional = If you choose none, it's put into its owner's graveyard.
decision-choose-protector = Choose { $permanent }'s protector
decision-choose-player-for = Choose a player for { $permanent }
decision-choose-opponent-for = Choose an opponent for { $permanent }
decision-choose-opponent-hand = Choose an opponent whose hand to look at
decision-choose-enchanted = Choose what { $aura } enchants
decision-choose-enchanted-detail = It isn't cast, so it doesn't target.
decision-miracle = Choose whether to reveal { $card } for its miracle
# $cost: the miracle cost's mana symbols ("{1}{W}").
decision-miracle-detail = If you do, you may cast it for { $cost }.
decision-reveal-drawn = Choose whether to reveal { $card } as you draw it
decision-label-reveal-it = Reveal it
decision-label-dont-reveal-it = Don't reveal it
decision-choose-spell-mode = Choose the mode of { $spell }
# $player: who is casting the spell (the sentence's first word).
decision-choose-spell-mode-detail = { $player } is casting it; you choose its mode.
decision-assist = Help pay for { $spell }?
# $mana is generic mana: "{"{"}5{"}"}".
decision-assist-detail = { $player } is casting it and asks for your help: pay any amount up to { $mana }.
decision-pay-assisted = Pay { $mana } for { $spell }
decision-pay-assisted-detail = If you don't, it isn't cast and nobody pays anything.
decision-choose-mana-for-chosen-player = Choose the color of mana { $source } adds for you
decision-choose-mana-for-chosen-player-detail = { $player } activated it and chose you; you choose the color.
# $results are the results of the dice rolled ("2, 5").
decision-change-roll = You rolled { $results }. Change a result?
decision-ignore-roll = You rolled { $results }. Choose the roll to ignore
decision-ignore-other-players-roll = { $player } rolled { $results }. Choose the roll to ignore
decision-reroll-stored = Stored results: { $results }. Reroll any of them?
decision-label-reroll-no-more = Don't reroll any more
decision-label-keep-results = { $count ->
    [one] Keep the result
   *[other] Keep the results
  }
decision-label-ignore-roll = Ignore the { $result }
decision-label-reroll = Reroll { AN($result) }
# $from is the die's result now, $to what it becomes.
decision-label-change-result = { $card }: make the { $from } { AN($to) }
decision-label-exchange-with-power = { $card }: exchange the { $from } with its base power, { $to }
decision-label-exchange-with-toughness = { $card }: exchange the { $from } with its base toughness, { $to }
decision-choose-sector = Choose a sector for { $creature }
decision-label-sector = { $sector ->
        [alpha] Alpha
        [beta] Beta
       *[gamma] Gamma
    }
decision-choose-target-of-opponents-choice = Choose a target for { $source }
decision-choose-target-of-opponents-choice-detail = { $player } is casting or activating it; you choose this target.
decision-opening-hand = Choose cards from your opening hand to begin the game on the battlefield
decision-opening-hand-exile = { $card } began the game on the battlefield: exile { $count ->
    [one] a card
   *[other] { $count } cards
} from your hand
# Rule 615.7. $recipient: the shielded player or permanent ("you", a card name).
decision-prevention-shield = Choose which { $amount } damage dealt to { $recipient } the prevention shield prevents
decision-prevention-shield-detail = Several sources would deal it at the same time: choose a source once for each 1 of its damage to prevent.
decision-redirection-shield = Choose which { $amount } damage dealt to { $recipient } the redirection shield redirects
decision-redirection-shield-detail = Several sources would deal it at the same time: choose a source once for each 1 of its damage to redirect.
decision-prevention-shield-recipients = Choose which { $amount } damage the prevention shield prevents
decision-redirection-shield-recipients = Choose which { $amount } damage the redirection shield redirects
decision-shield-recipients-detail = Damage would be dealt at the same time to several of the players and permanents it protects: choose one once for each 1 of the damage dealt to it.
decision-prevention-division = Choose how { $card } prevents { $amount } of the damage { $source } would deal
decision-prevention-division-detail = It would deal damage at the same time to several of the players and permanents it protects: choose one once for each 1 of the damage to it to prevent.
decision-optional-prevention = Choose whether { $card } prevents { $amount } of the damage { $source } would deal to { $recipient }
decision-optional-prevention-detail = { $damage } damage would be dealt.
decision-label-prevent-it = Prevent it
decision-label-dont-prevent-it = Don't prevent it

## "As this enters, choose ..." (rule 614.12a).

decision-enter-creature-type = Choose a creature type for { $permanent }
decision-enter-color = Choose a color for { $permanent }
decision-enter-second-color = Choose a second color for { $permanent }
decision-enter-card-name = Choose a card name for { $permanent }
decision-enter-nonland-card-name = Choose a nonland card name for { $permanent }
decision-enter-land-card-name = Choose a land card name for { $permanent }
decision-enter-creature-card-name = Choose a creature card name for { $permanent }
decision-enter-artifact-card-name = Choose an artifact card name for { $permanent }
decision-enter-nonbasic-land-card-name = Choose a nonbasic land card name for { $permanent }
decision-enter-not-basic-land-card-name = Choose a card name other than a basic land card name for { $permanent }
decision-enter-nonartifact-nonland-card-name = Choose a nonartifact, nonland card name for { $permanent }
decision-enter-noncreature-nonland-card-name = Choose a noncreature, nonland card name for { $permanent }
decision-enter-odd-or-even = Choose odd or even for { $permanent }
decision-label-even = Even
decision-label-odd = Odd
decision-enter-direction = Choose left or right for { $permanent }
decision-label-left = Left
decision-label-right = Right
decision-enter-pay-any-life = Choose how much life to pay as { $permanent } enters
decision-enter-becomes = Choose what { $permanent } becomes
# $life: the life to pay.
decision-enter-pay-life-or-tapped = Pay { $life } life, or { $permanent } enters tapped
decision-label-pay-life = Pay { $life } life
decision-label-enter-tapped = Enter tapped
decision-enter-card-type = Choose a card type for { $permanent }
decision-enter-basic-land-type = Choose a basic land type for { $permanent }
decision-enter-land-type = Choose a land type for { $permanent }
decision-enter-second-basic-land-type = Choose the second basic land type for { $permanent }
decision-enter-planeswalker-type = Choose a planeswalker type for { $permanent }
# $first, $second: the two anchor words, from the card's text.
decision-enter-anchor-word = Choose { $first } or { $second } for { $permanent }
decision-enter-anchor-word-unknown = Choose one of { $permanent }'s anchor words
# $count: how many abilities are chosen together.
decision-enter-abilities = { $count ->
    [one] Choose an ability for { $permanent }
   *[other] Choose { $count } abilities for { $permanent }
}
decision-enter-tapped = Have { $permanent } enter tapped?
# $quality: what to behold ("a Dragon").
decision-enter-behold-or-tapped = Behold { $quality }, or { $permanent } enters tapped
decision-enter-behold-or-tapped-any = Behold, or { $permanent } enters tapped
decision-enter-behold-detail = To behold, reveal one from your hand or choose one you control.
decision-label-behold = Behold
decision-enter-reveal-or-tapped = Reveal { $quality } from your hand, or { $permanent } enters tapped
decision-label-reveal = Reveal
decision-enter-riot = Choose whether { $permanent } enters with a +1/+1 counter or haste
decision-enter-counter = Choose a kind of counter { $permanent } enters with
decision-label-counter = { $counter } counter
decision-label-plus-one-counter = +1/+1 counter
decision-enter-tribute = Choose whether to put { $count ->
    [one] a +1/+1 counter
   *[other] { $count } +1/+1 counters
} on { $permanent } as it enters (tribute)
decision-label-pay-tribute = Put { $count ->
    [one] a +1/+1 counter
   *[other] { $count } +1/+1 counters
} on it
decision-label-decline-tribute = Don't pay tribute
decision-label-haste = Haste
decision-enter-unleash = Choose whether { $permanent } enters with an additional +1/+1 counter (unleash)
decision-label-no-counter = No counter
decision-enter-number = Choose a number from { $min } to { $max } for { $permanent }
decision-enter-number-at-least = Choose a number, { $min } or more, for { $permanent }
decision-enter-read-ahead-detail = It enters with that many lore counters; chapters below that number don't trigger this turn.
# What a permanent may become (rule 208.2b): $characteristics are its
# power/toughness and types ("1/6 Wall"), $abilities what it gains.
decision-becomes-with = { $characteristics } with { $abilities }
decision-becomes-unchanged = Unchanged
# A power and toughness ("1/6").
decision-pt = { $power }/{ $toughness }
# Words of a type line side by side ("1/6 Wall").
decision-words-joined = { $first } { $rest }

## Choices an effect asks for as it resolves (rule 608.2d).

decision-discard-to-library = Choose discarded cards to put on top of your library instead
decision-behold-detail = Reveal it from your hand or choose it among your permanents.
# $counters: "2 -1/-1 counters".
decision-blight = Choose a creature you control to put { $counters } on
decision-blight-detail = Blight { $count }.
# $what: what to choose, as its text has it ("a creature", "2 lands").
decision-sacrifice = Sacrifice { $what }
# $position: decision-position-*; $whose: whose library.
decision-top-or-bottom = Put the card { $position } or on the bottom of { $whose } library
# Rule 701.30c. $card: the card revealed clashing; $whose: whose library.
decision-clash-top-or-bottom = Clash: leave { $card } on top of { $whose } library or put it on the bottom
decision-position-top = on top
decision-position-second = second from the top
decision-position-third = third from the top
decision-position-nth = { $position }th from the top
decision-label-on-the-bottom = On the bottom
decision-mutate-over = Mutate { $card } over or under { $creature }
decision-label-over = Over
decision-label-under = Under
decision-tap-any-number = Choose any number of { $what } to tap
decision-cast-copy = Cast the copy of { $card }
decision-cast-copy-free = Cast the copy of { $card } without paying its mana cost
decision-you-may-cast-it = You may cast it.
decision-you-may-play-it = You may play it.
decision-label-dont-cast-it = Don't cast it
decision-cast-one-of-copies = Cast one of the copies
decision-without-paying-its-mana-cost = Without paying its mana cost.
decision-label-dont-cast = Don't cast
decision-cast-any-of = Cast any number of { $what } from among the cards
decision-cast-up-to = Cast up to { $what } from among the cards
decision-without-paying-their-mana-costs = Without paying their mana costs.
decision-label-stop-casting = Stop casting
decision-play-and-cast-any-of = Play lands and cast spells from among the cards
decision-play-and-cast-any-of-free = Spells without paying their mana costs; each land as one of your land plays.
decision-play-and-cast-any-of-detail = Each land as one of your land plays.
decision-label-stop = Stop
# Rule 712.9: an effect plays a land // land card; $card: its name.
decision-play-land-face = Choose which face of { $card } to play as a land
decision-label-dont-play = Don't play it
# Casting a card as an effect resolves. $card: its name (or
# decision-card-transformed); $cost: the cost paid ("{2}{R}", "{1} and
# discard a card").
decision-cast = Cast { $card }
decision-play = Play { $card }
decision-play-free = Play { $card } without paying its mana cost
decision-cast-free = Cast { $card } without paying its mana cost
decision-cast-for = Cast { $card } for { $cost }
decision-cast-with-additional-cost = Cast { $card } by paying { $cost } in addition to its other costs
decision-cast-for-miracle = Cast { $card } for its miracle cost, { $cost }
decision-cast-for-madness = Cast { $card } for its madness cost, { $cost }
# One of several cards, in the place of $card ("Cast a sorcery spell from
# your hand without paying its mana cost"). $what: the spell ("a sorcery spell").
decision-a-spell-from-your-hand = { $what } from your hand
decision-a-spell-from-your-graveyard = { $what } from your graveyard
decision-a-spell-from-among-the-cards = { $what } from among the cards
decision-card-transformed = { $card } transformed
decision-card-face-down = { $card } face down
decision-you-may-cast-it-or-hand = You may cast it. If you don't, it's put into your hand.
decision-must-cast = It must be cast if able.
decision-must-play = It must be played if able.
# $what: the permanents whose mana abilities may be activated ("lands you control").
decision-must-play-with-mana-from = It must be played if able. Only mana abilities of { $what } can be activated for it, and only as much as it takes.
decision-label-no-mana-for-it = Don't activate mana abilities for it
decision-label-cant-be-cast = It can't be cast
decision-label-put-into-hand = Put it into your hand
decision-untap-up-to = Untap up to { $what }
decision-separate-piles = Separate the cards into two piles
# Rule 700.3: more than two piles, made one at a time; $pile is the one being made.
decision-separate-into-piles = Separate the cards into { $count } piles: choose the cards for pile { $pile }
# $count: how many piles.
decision-separate-piles-at-random-detail = Then one of the { $count } piles is chosen at random.
# $player: who chooses (the sentence's first word); $count: how many piles.
decision-separate-many-piles-detail = { $player } then chooses one of the { $count } piles.
# Rule 406.3: the cards named form the face-down pile; the rest the face-up pile.
decision-separate-face-down-pile = Choose the cards for the face-down pile; the rest form the face-up pile
# $player: who chooses (the sentence's first word).
decision-separate-piles-detail = { $player } then chooses one of them.
# $player: who chooses (the sentence's first word), once every player has separated theirs.
decision-separate-piles-chosen-later-detail = { $player } chooses one of them once every player has separated theirs.
decision-choose-pile = Choose a pile
# $chosen, $other: what becomes of each pile (decision-pile-*).
decision-choose-pile-detail = The chosen pile { $chosen }; the other { $other }.
decision-pile-face-up = is turned face up
decision-pile-stays = stays where it is
decision-pile-goes = goes { $destination }
decision-label-first-pile = First pile
decision-label-second-pile = Second pile
# $pile: the pile's number, from 3.
decision-label-nth-pile = Pile { $pile }
# $chosen, $other: what becomes of each pile (decision-pile-*), for more than two piles.
decision-choose-pile-of-many-detail = The chosen pile { $chosen }; the others { $other }.
# $until: how long (decision-until-*).
decision-grant-play = Choose up to { $cards } you may play { $until }
decision-grant-cast = Choose up to { $cards } you may cast { $until }
decision-until-end-of-turn = this turn
decision-until-end-of-your-next-turn = until the end of your next turn
decision-until-during-your-next-turn = during your next turn
decision-until-while-exiled = for as long as they remain exiled
decision-until-while-you-control-source = for as long as you control the source
decision-until-while-source-on-battlefield = for as long as the source remains on the battlefield
decision-until-source-exiles-another = until another card is exiled with the source
decision-until-your-next-end-step = until your next end step
decision-until-that-players-next-end-step = until that player's next end step
decision-until-your-next-upkeep = until your next upkeep
decision-until-your-next-turn = until your next turn
decision-until-end-of-combat-on-your-next-turn = until end of combat on your next turn
# $counter: "a +1/+1 counter", "an oil counter".
decision-choose-objects-counter = Choose { $what } to put { $counter } on
decision-choose-objects-counter-removed = Choose { $what } to remove { $counter } from
decision-choose-objects-up-to-counter = Choose up to { $what } to put { $counter } on
decision-choose-objects-up-to-counter-removed = Choose up to { $what } to remove { $counter } from
decision-counter-noun = { $counter } counter
decision-choose-objects-per-type = Choose { $what } of each permanent type
decision-choose-ring-bearer = Choose a creature to be your Ring-bearer
# Permanents that a state-based action would put into the graveyard as what
# happens instead of a player losing the game would move them elsewhere.
decision-choose-to-graveyard = Choose { $what } to put into the graveyard
decision-choose-to-graveyard-detail = The others are moved by what happens instead of losing the game
decision-vote = Vote
# Another player whose vote this player chooses ("Choose Bob's vote").
decision-vote-for-another = Choose { $whose } vote
decision-vote-secretly = The vote stays secret until all votes are revealed.
decision-choose-objects = Choose { $what }
decision-choose-objects-up-to = Choose up to { $what }
decision-fateseal = Fateseal { $count }
decision-fateseal-detail = Choose the cards to put on the bottom of { $whose } library; the rest stay on top.
decision-scry = Scry { $count }
decision-scry-detail = Choose the cards to put on the bottom of your library; the rest stay on top.
decision-surveil = Surveil { $count }
decision-surveil-detail = Choose the cards to put into your graveyard; the rest stay on top.
# $destination: decision-destination-*.
decision-choose-cards = Choose { $cards } to put { $destination }
# $rest: what happens to the cards not chosen ("The rest are exiled.").
decision-choose-cards-ordered = { $rest } The first you choose ends up on top.
decision-destination-hand = into your hand
decision-destination-battlefield = onto the battlefield
decision-destination-battlefield-tapped = onto the battlefield tapped
decision-destination-graveyard = into the graveyard
decision-destination-exile = into exile
decision-destination-top-of-library = on top of the library
decision-destination-bottom-of-library-any-order = on the bottom of the library in any order
decision-destination-exile-face-down = into exile face down
decision-destination-battlefield-face-down = onto the battlefield face down
decision-destination-battlefield-attached = onto the battlefield attached to it
decision-destination-stay = aside, revealed
decision-destination-face-up = face up where they are
decision-rest-shuffle-library = The library is then shuffled.
decision-rest-bottom-random = The rest go on the bottom of the library in a random order.
decision-rest-graveyard = The rest go into the graveyard.
decision-rest-exile = The rest are exiled.
decision-rest-hand = The rest go into their owner's hand.
decision-rest-bottom-any = The rest go on the bottom of the library in any order.
decision-from-outside-game = Choose { $card } you own from outside the game to put into your hand
decision-from-outside-game-up-to = { $count ->
    [one] You may bring in one more card.
   *[other] You may bring in up to { $count } more cards, one at a time.
}
decision-from-outside-game-to-top = Choose { $card } you own from outside the game to put on top of your library
decision-from-outside-game-or-objects = Choose { $card } you own from outside the game, or one of the listed cards, to put into your hand
decision-from-outside-game-or-objects-to-top = Choose { $card } you own from outside the game, or one of the listed cards, to put on top of your library
decision-label-choose-none = Choose none
decision-reveal-from-outside-game = Reveal up to { $cards } you own from outside the game with different names
# $player: who chooses (the sentence's first word).
decision-reveal-from-outside-game-detail = { $player } then chooses one to put into your hand.
decision-label-reveal-none = Reveal none
decision-label-stop-revealing = Stop revealing
decision-choose-revealed = Choose a revealed card to put into { $whose } hand
decision-search = Search for { $cards }
decision-search-detail = Choose them one at a time.
decision-search-detail-different-names = Choose them one at a time, each with a different name.
decision-label-find-nothing = Find nothing
decision-choose-found = Choose { $count ->
    [one] 1 more card
   *[other] { $count } more cards
} of the found cards to put into { $whose } hand
decision-rest-shuffled-into-library = The rest are shuffled into the library.
decision-remove-counters = Choose the counters to remove from { $permanent }
decision-move-counters = Choose the counters to move from { $from } onto { $to }
decision-label-move-none = Move none
decision-label-move = Move { $counters }
decision-label-remove-none = Remove none
# $counters: the counters removed ("a +1/+1 counter and 2 oil counters").
decision-label-remove = Remove { $counters }
decision-counter-kind = Choose a kind of counter on { $permanent }
decision-counter-kind-optional = Choose a kind of counter on { $permanent } to put another of on it, or none
decision-counter-kind-detail = It gets another counter of that kind.
decision-counter-kind-move = Choose a kind of counter on { $permanent } to move onto { $onto }
decision-counter-kind-move-detail = A counter of that kind moves.
decision-attack-target = Choose what { $creature } attacks
decision-fight = Choose what fights { $creature }
decision-damage-recipient = Choose the player or planeswalker to deal the damage to
decision-change-text = Choose a word to change, and what it becomes
# $from, $to: the word replaced and its replacement ("red to blue").
decision-label-change-text = { $from } to { $to }
decision-change-creature-type = Choose the creature type to replace
# $kind is the creature type the effect puts in its place.
decision-change-creature-type-to = Choose the creature type to replace with { $kind }
# $kind: the creature type being replaced.
decision-change-creature-type-from = Choose the creature type to replace { $kind } with
# $kinds: the creature types it can't become ("Elf or Goblin").
decision-change-creature-type-not = It can't be { $kinds }.
decision-creature-type = Choose a creature type
# $options: the creature types to choose among ("Elf, Goblin or Merfolk").
decision-choose-among = Choose { $options }
decision-choose-secretly = Your choice stays secret until it's revealed.
decision-card-name = Choose a card name
decision-nonland-card-name = Choose a nonland card name
decision-land-card-name = Choose a land card name
decision-creature-card-name = Choose a creature card name
decision-artifact-card-name = Choose an artifact card name
decision-nonbasic-land-card-name = Choose a nonbasic land card name
decision-not-basic-land-card-name = Choose a card name other than a basic land card name
decision-nonartifact-nonland-card-name = Choose a nonartifact, nonland card name
decision-noncreature-nonland-card-name = Choose a noncreature, nonland card name
decision-color = Choose a color
decision-card-type = Choose a card type
decision-friend-or-foe = Choose friend or foe for { $player }
decision-friend = Friend
decision-foe = Foe
decision-permanent-type = Choose a permanent type
decision-colors = Choose one or more colors
decision-colors-detail = Any combination of them.
decision-number = Choose a number from { $min } to { $max }
decision-number-at-least = Choose a number, { $min } or more
decision-number-among = Choose a number
decision-label-number = { $number }
decision-number-guess = Guess which number { $player } chose
# $least: the lowest bid that tops the high bid.
decision-bid-life = Bid { $least } or more life, or 0 to let the high bid stand
# $whose: whose the high bid is (the sentence's first word; decision-whose-*).
decision-bid-life-detail = { $whose } bid of { $high } life is the high bid. The high bidder loses that much life.
decision-label-let-bid-stand = Let it stand
decision-activate-mana-abilities = Activate a mana ability of each of these permanents
# $count: how many permanents are left.
decision-activate-mana-abilities-detail = { $count ->
    [one] 1 permanent left.
   *[other] { $count } permanents left.
}
decision-choose-dungeon = Choose a dungeon to venture into
decision-choose-room = Choose the next room of { $dungeon }
decision-fallback-the-dungeon = the dungeon
decision-basic-land-type = Choose a basic land type
decision-land-type = Choose a land type
decision-planeswalker-type = Choose a planeswalker type
decision-nonbasic-land-type = Choose a nonbasic land type
decision-divide-damage = Divide { $source }'s { $amount } damage
decision-divide-damage-detail = Among any number of { $what }.
decision-distribute-counters = Distribute { $counters } among any number of { $what }
decision-hybrid-mana = Choose the type of mana to add
# $mana: a kind of mana ("red").
decision-label-mana = { $mana } mana
decision-order-timestamps = Order the permanents that entered at the same time
decision-order-timestamps-detail = The first you choose gets the earliest timestamp.
decision-order-cards-bottom = Order the cards going on the bottom of the library
decision-order-cards-top = Order the cards going on top of the library
decision-order-cards-graveyard = Order the cards put into your graveyard
decision-order-cards-detail = The first you choose ends up on top.
decision-arrange-graveyard = Put the cards in your graveyard in any order
decision-library-positions = Choose the cards to put on top of your library
decision-library-positions-detail = The first you choose ends up on top; the rest go on the bottom.
decision-library-positions-bottom = Order the cards going on the bottom of your library
decision-library-positions-bottom-detail = The first you choose is the highest.
decision-choose-one = Choose one
# An optional replacement effect (rule 614.1a): $source, its card's name;
# $instead, what it would do (decision-instead-*).
decision-apply-replacement = { $source }: { $instead }
decision-instead-token-copies = create that many tokens that are copies of it instead
# $what, what to choose among ("another creature").
decision-instead-copies-of-chosen = choose { $what } and create that many tokens that are copies of it instead
decision-instead-double = twice that many instead
# $token: the token's name.
decision-instead-tokens = create that many { $token } tokens instead
decision-instead-other-tokens = create other tokens instead
decision-instead-apply = apply it instead
decision-instead-exile = exile it instead
decision-instead-shuffle-into-library = shuffle it into its owner's library instead
decision-instead-top-of-library = put it on top of its owner's library instead
decision-instead-bottom-of-library = put it on the bottom of its owner's library instead
decision-instead-to-hand = return it to its owner's hand instead
decision-instead-your-control = have it enter under your control instead
# An optional replacement of being put into a graveyard (rules 614.1a,
# 616.1): $card, the card's name; $instead, what it would do
# (decision-instead-*).
decision-optional-replacement = { $card } would be put into a graveyard: { $instead }?
decision-optional-redirection = { $source } would deal { $amount } damage to { $recipient }: is it dealt to { $to } instead?
decision-apply-replacement-detail = You may apply this replacement effect.
decision-apply-replacement-ways-detail = You may apply this replacement effect in one of these ways.
decision-label-dont-apply-it = Don't apply it
decision-label-yes = Yes
decision-label-no = No
decision-proliferate = Proliferate
decision-proliferate-detail = Choose any number of permanents and players with counters; each gets another counter of each kind it already has.
decision-choose-cost = Choose a cost to pay
decision-label-pay = Pay
decision-label-dont-pay = Don't pay
# A cost paid as an effect resolves (rule 118.12), in parts joined as a
# list: $mana is mana symbols ("{2}{U}"), $life an amount of life.
decision-pay-cost = Pay the cost
decision-pay-part-mana = pay { $mana }
decision-pay-part-any-amount-of = pay any amount of { $mana } (only { $mana } mana)
decision-pay-part-any-number-of-times = pay { $mana } any number of times
decision-pay-part-waterbend = waterbend { $mana }
decision-pay-part-life = pay { $life } life
# Life after mana: "pay {2} and 3 life".
decision-pay-part-and-life = { $life } life
decision-pay-part-exile-from-graveyard = exile { $cards } from your graveyard
decision-pay-part-collect-evidence = collect evidence { $amount }
decision-pay-part-sacrifice = sacrifice { $permanent }
decision-pay-part-discard = discard { $cards }
decision-pay-part-exile = exile { $cards }
decision-pay-or-countered = Otherwise { $item } is countered.
# New targets for a spell or ability (rules 115.7, 707.10c). $what: the
# spell's name, decision-ability-of or decision-copy-of; $targets: what it
# targets now; $count: how many targets.
decision-new-targets = Choose new targets
decision-new-targets-for = Choose new targets for { $what }
decision-new-target-must = Choose { $count ->
    [one] a new target
   *[other] new targets
} for { $what }
decision-ability-of = the ability of { $source }
decision-copy-of = the copy of { $spell }
decision-new-targets-must = It targets { $targets }; { $count ->
    [one] that target
   *[other] those targets
} must change to another legal one.
decision-new-targets-keep = It targets { $targets }; you may keep { $count ->
    [one] that target
   *[other] those targets
}.
