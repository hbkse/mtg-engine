# Rules intentionally not cited

The coverage goal (`cargo run --example rules_coverage -- --with-skipped`) is
that every in-scope rule is either cited in `src/` or listed here with a
reason. Every rule number on a `- ` line before its ` — ` counts as skipped.
When one of these rules gets implemented (a card needs it), cite it in the
code and remove it from this file; the tool reports rules listed here that
are also cited.

## Section headers

The coverage tool counts only `NNN.N` citations, so the bare section numbers
are headers with nothing of their own to implement.

- 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 115, 116, 117, 118, 119, 120, 121, 122 — section headers
- 200, 201, 202, 204, 205, 207, 208, 209 — section headers
- 300, 301, 302, 303, 304, 305, 306, 307, 308 — section headers
- 400, 401, 402, 403, 404, 405, 406, 408 — section headers
- 500, 501, 502, 503, 504, 505, 506, 507, 508, 509, 510, 511, 512, 513, 514 — section headers
- 600, 601, 602, 603, 604, 605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616 — section headers
- 700, 701, 702, 703, 704, 705, 707, 708, 710, 712, 713, 715, 716, 717 — section headers
- 706 — section header
- 701.69 — subsection header of set-specific keyword actions (below)

## Tournament play, deck construction and physical cards

- 100.2b — deck construction for constructed and limited play
- 100.3 — physical game supplies (coins, dice, counters)
- 100.4a, 100.4b — sideboarding between games of a match and sideboard sizes (a game's sideboard, cards outside it, is rule 100.4 / 400.11)
- 100.5 — minimum deck size (decks are given to a game whole)
- 100.6, 100.6b — tournaments and finding them
- 103.2 — the pregame steps' header (sideboards and companions are cited by their own rules)
- 104.3k, 104.4i — judge penalties and intentional draws in tournaments
- 108.2a — card sizes
- 113.6n — abilities that modify deck construction
- 201.3, 201.3a, 201.3b, 201.3c, 201.4g — interchangeable names of reprints printed under other names (cards are identified by Oracle id here)
- 201.6 — secondary title bars on promotional printings
- 701.23j — searching outside the game (the sideboard) for a card

## Hidden information and table talk

The engine works on the whole game state; who may see each object is
derived for clients (`GameState::visible_to`, `GameState::view_for`, rules
400.2, 401.2, 402.3, 406.3, 701.20, 708.5). These are about how players
handle and announce what they see, not what they may see.

- 106.4a, 106.4b — announcing what mana remains in the pool (the pool is public state)
- 406.4 — keeping exiled piles apart (every graveyard and exiled card is its own object in the state)
- 701.20c — revealing a revealed card again
- 701.23e — found cards aren't revealed unless the effect says so
- 712.4 — who may look at both faces of a double-faced card (both faces are part of its definition, which clients show)
- 713.3 — who may look at both sides of a meld card (both faces are card data, which clients show)

## Multiplayer only

- 104.2d, 104.3i, 104.4h — the Emperor variant's win, loss and draw
- 104.2c — a team win in a multiplayer game between teams; two-player games only
- 702.26k — phased-out permanents of a player who leaves the game; the game is over then, with two players
- 104.3f — winning and losing simultaneously only arises when a team wins while a member loses; with two players, a win is the opponent's loss
- 506.7 — "had to attack" is checked only by Firkraag (goad, against one of several opponents)
- 601.7a, 602.3a — which of several opponents makes a choice
- 603.9, 603.10f — "when a player loses the game" can only resolve in a game that goes on without them

## Casual variants and supplementary cards

- 103.1c — Power Play (a Conspiracy card) makes its controller start
- 103.3a — supplementary decks (planar, scheme, attraction decks)
- 109.2d — "this scheme" (Archenemy)
- 205.3n — planar types (Planechase)
- 205.4h — ongoing schemes (Archenemy)
- 400.9, 400.10 — objects in the command zone turned face down or moved within it (Commander, schemes, planes)
- 607.2p — a characteristic-defining choice made before the game (only commanders choosing a color: Clara Oswald, The Prismatic Piper, Faceless One)
- 613.7h — timestamps of face-up planes, phenomena and schemes
- 704.6 — state-based actions of variant formats
- 108.5 — nontraditional cards starting the game in the command zone (planes, schemes, conspiracies, vanguards)
- 103.2e, 109.4g, 116.2j, 205.3r, 400.4b, 613.7j, 702.106, 702.106a, 702.106b, 702.106c, 702.106d, 702.106e, 702.106f — conspiracy cards and hidden agenda (Conspiracy Draft)
- 103.4b, 103.5a, 109.4e, 119.1b, 613.7i — vanguard cards
- 701.31, 701.31b — planeswalking (Planechase)
- 701.32, 701.32b, 701.32c — setting a scheme in motion (Archenemy)
- 701.33, 701.33b — abandoning a scheme (Archenemy)
- 100.2c, 103.2c, 103.4c, 104.3j, 119.1c, 702.139d, 704.6c, 704.6d — the Commander variant (rule 903): its deck rules, command zone start, starting life, commander damage and companions in Commander
- 702.124b, 702.124c, 702.124d, 702.124e, 702.124f, 702.124g — two commanders: deck size, color identity and which partner ability pairs them (Commander)

## Un-set only

- 100.7 — cards for casual play not covered by the rules (Un-sets)
- 107.17, 107.17a — the ticket symbol and ticket costs (Unfinity)
- 603.1b — "all" of several trigger conditions (only All-Star Kicker, a Mystery Booster playtest card)
- 706.5, 706.8, 706.8a, 706.8b, 706.8c — rolling two dice for Celebr-8000 and storing results for Centaur of Attention (Unfinity)
- 701.45 — assemble puts Contraptions onto the battlefield (Unstable)

## Set-specific mechanics

- 715.1, 717.1 — the printed layout of Saga and Class cards (striated text box, illustration placement), no rules effect
- 717.2c — "to gain a Class level" (no card in the data says it)
- 111.10c, 111.10d, 111.10e, 111.10h, 111.10u, 111.10v, 111.10w — predefined Gold, Walker, Shard, Powerstone, Lander, Mutagen and Vibranium tokens, each created by one set's cards
- 303.4k — an Aura turned face up (only creature cards are turned face up for their mana cost, and no Aura in the data has morph or disguise)
- 713.8b — the relative timestamp order of a melded permanent's two cards as they're exiled (no card in the data tells cards in exile apart by timestamp)
- 701.27j — an effect making a front-face-up spell enter transformed (no card in the data has one)
- 506.4e — a permanent being attacked that's both a planeswalker and a battle (no card in the data is both)
- 400.7k, 702.35c — finding a card discarded with madness once its trigger put it into a graveyard (no implemented card refers to a discarded card after the madness trigger resolved)
- 706.2a, 706.2b — modifiers to a die's result, optional, with costs, or several at once (no card in the data modifies a result; Pixie Guide and Barbarian Class roll an extra die, rule 706.6)

## Rules for a single named card or keyword variant

- 612.7 — Spy Kit gives "all names of nonlegendary creature cards"
- 702.21b — ward {X} (only Minthara, Merciless Soul)
- 707.14 — Magar of the Magic Strings notes a card's name

## Descriptive or definitional, nothing to implement

- 702.1d — "with flying" and "with a flying ability" mean the same (one filter for both)
- 702.30b — Urza block echo cards printed without an echo cost have errata (card data: their Oracle text states the cost)
- 706.1b — players may agree to a digital substitute for a die (the engine's generator is one)
- 107.4g — {H} in rules text stands for any Phyrexian symbol
- 107.9 — Odyssey's tombstone icon
- 107.10 — Future Sight's type icons
- 107.13 — the color indicator symbol (color indicators are rule 204, implemented)
- 712.2a, 712.3a, 712.3c — the front-face symbols and hint bars printed on double-faced cards
- 712.2c — the back face's power and toughness printed on a front face (reminder text)
- 108.6 — pointer to section 2
- 110.4c — a permanent that loses all its permanent types is still a permanent (nothing removes such a permanent)
- 113.2a — abilities can be beneficial or detrimental
- 201.1 — where the name is printed
- 201.5c — rules text may use a shortened name (card definitions refer to "this")
- 205.3f — obsolete and retroactive subtypes (errata in Oracle)
- 207.1, 207.2, 207.2a, 207.2b, 207.2d, 207.3 — the text box, reminder text, flavor text, flavor words and decorative icons
- 306.4, 306.7 — former planeswalker rules
- 308.3 — the old "tribal" card type, errata'd to kindred
- 403.5, 406.8 — former names of the battlefield and the exile zone
- 601.1, 602.1d, 701.7c, 701.18d, 701.18e — former wording ("play" a spell or ability, "put" tokens onto the battlefield)
- 607.1a — an ability granted within another ability counts as printed for linking
- 609.5 — a card's text says how to break its ties
- 716.1 — the adventurer card frame (what its inset frame means is 716.2)
- 614.3, 615.3 — no special restrictions on casting spells that create replacement or prevention effects
- 701.23g — a player may search even when the rest of the instruction can't be done (searches are always allowed)
- 701.1 — keyword actions use plain English verbs unless defined (nothing to implement: each defined action is its own rule)

## No card in the Oracle card reference uses it

General rules with nothing to test: a search of the whole Oracle card
reference (Scryfall's oracle-cards data) found no card whose text brings
them up. Implement them when one appears.

- 101.4d — restarting APNAP order when a nonactive player's choice makes an earlier player choose again (no card's simultaneous "each player chooses" leads to a further choice by an earlier player)
- 113.6c — an ability stating the zones it doesn't function in (no card is worded that way)
- 701.72c — an ability referring to permanents "assimilated with [this object]", linked to the one that assimilated them (no card is worded that way)
- 122.9 — a sacrifice-cost activated ability putting its counters on another object (current Oracle wording has none; such cards now trigger on dying, rule 122.8)
- 601.7b, 602.3b — the controller and another player acting while a spell is being cast or an ability activated (no card; gift's promise is made by the caster alone, and the opponent acts on resolution)
- 603.7f — a delayed trigger created by a static ability's replacement effect (only a resolving spell, Cosmic Intervention, does this)
- 603.7h — a delayed trigger that waits for the ability creating it to have resolved a number of times in a turn (no card in the data; "if this is the third time this ability has resolved this turn" is a condition read as it resolves, `Amount::ThisAbilityResolutionsThisTurn`)
- 601.5 — targets or a division that are legal only through a choice made later in casting (a cast's choices travel in one action and are judged together, but no card in the data has such a target; targets depending on kicker or an optional cost, declared earlier, 601.2b, are built)
- 614.13b — a replacement that mills or exiles from a library while a card enters from it (no card in the data has an entering replacement that mills or exiles)
- 607.2j — an ability referring to a variable additional cost paid "as [this] was cast" (no card)
- 701.25b — surveilling additional cards (no card)
- 701.68d — an ability that triggers whenever a player blights (no card in the data triggers on blighting)
- 702.174i — "gift an Octopus" (no card in the data gifts one, and its 8/8 blue Octopus token isn't in the token data)
- 702.5c — an Aura with several enchant abilities (no card has two, and nothing grants enchant)

## Meld: the list of pairs is card data

- 713.2, 713.2a, 713.2b, 713.2c, 713.2d, 713.2e, 713.2f, 713.2g — the seven meld pairs: each pair is card data (`CardDefinition::melds_with` on each front face, `meld_back_face` on the combined back face), not engine code

## Crew: cases no card in the data reaches

- 702.122d — "can't crew Vehicles" (no card in the data says it)

