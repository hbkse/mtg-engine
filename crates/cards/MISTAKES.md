# Mistakes cards have made

Mistakes the compiler and the tests let through. Add a line when several cards share a new one, and delete one that a test now catches. How the test harness works is in `crates/testing/src/lib.rs`.

Filters
- `.with_type(X)` after `creature()` widens to "creature or X". "Artifact creature" is `.with(Predicate::Type(vec![CardType::Artifact]))`.
- "Goblins you control", "another Goblin", "target Goblin" mean any permanent of that subtype, not only creatures: `permanent().subtype(..)`. Check the outer filter too. In "each Spider and legendary creature" the noun is shared: creatures.
- "This or another [qualified] creature": the qualifier applies only to the other one, `any_of([attached_self(), <qualified>])`.
- `count(filter)` adds no controller: "for each X you control" needs `.you_control()`.
- In a nested filter, the spell or creature that triggered is `Predicate::Is(Objects::Triggering)`, a target `Predicate::IsTarget(i)`. `targeted_by(i)` means "targeted by".
- `controlled_by_that_player()` inside an `EventFilter` never matches: use `EventPredicate::PlayerIs(PlayerRef::ThatPlayer)`.
- Each time the text says "target" is a new instance, which may choose the same object again: "2 damage to target creature and 2 damage to target player or planeswalker" needs `.separate_word()` on the second spec (115.3). "Another target" and "two targets" don't.
- `cast_from(FilterZone::Graveyard)` is any graveyard: "from your graveyard" also needs `.you_own()`.
- "Blocking creature" is `.is_blocking()`, not `.blocking(creature)`, which asks what the attacker is now.

Naming what the text refers to
- What an instruction did has the name you give it: `effect.named("exiled")`, then `Objects::named("exiled")`, `Amount::named("exiled")` ("that many"), and in a filter `.among(..)` or `.other_than(..)` with it. An instruction that did nothing leaves its name empty. A later one adds to a name with `.joining(..)`, and `Effect::call("x", objects)` names objects nothing was done to.
- Names reach into the delayed and reflexive triggers the ability makes (603.7c) and the abilities it gives ("copy the exiled card"), and nowhere else.
- The engine gives a few (`Name::GIVEN`): the objects a "one or more" ability triggered on are `Name::GROUP`, what paid a `PayOrElse` is `Name::PAID`, and what an "as this enters" chose or exiled is `Name::CHOSEN` or `Name::EXILED`.
- How many a "one or more" ability triggered on is `Amount::EventAmount`. For discards, `EventFilter::discarded(..)` needs `.object(ObjectFilter::in_zone(FilterZone::Any))` to count them.
- "That card's mana value", after putting it onto the battlefield, is the card's, not the permanent's (it may enter as a copy): `Quantity::CardManaValue`.
- "Destroy or exile X, then create a copy of it" copies what the destroying or exiling is named, not `Target(i)`, which is the permanent it was.
- What a trigger is about has names too: "it" or "that creature" is `Objects::Triggering`, "that player" is `PlayerRef::Triggering`, and the event's other object is `Objects::TriggeringOther`. `Target(i)` is only ever one of the ability's own targets. A replacement effect's `Instead::Effect` and what follows a prevention use the same names.
- Which is which is the event's to say (`GameEvent`, `GameEvent::related`). `Trigger::deals_damage(..)` is about the source, and the damaged permanent is the other object. A `DamageDealt` filter with `.object(permanent)` is the other way round. A `Targeted` trigger is about the spell or ability, and what it targeted is the other object.
- On an activation event, use `.object(filter)` when the text says "that permanent's controller": `.source(filter)` brings nothing along.
- "That player", for whoever cast the spell that triggered, is `PlayerRef::Triggering`. `ControllerOf(That::Triggering)` is whoever controls the spell by then.
- `Condition::Matches`, and a filter with a named object (`Is(..)`, `.among(..)`), judge a permanent that's gone as it last existed. "If it's still on the battlefield" puts the named one inside `any_of(vec![..])`.
- In `Effect::change_target_to(i, filter)` the filter is about the redirected spell, so `attached_self()` isn't your card: name it first, `Effect::call("this", Objects::This)`, and use `.among(Objects::named("this"))`.
- "Exile this card from your graveyard. If you do, …" exiles `Objects::Matching(card_in_graveyard().this())`, named, and checks the name isn't empty: `Objects::This` counts as exiled though it left in response (400.7).
- A delayed or reflexive trigger keeps what its creator was about, for each name its own event has nothing for. Its creator's targets keep their numbers after its own.

Optional and required
- "You may [effect] target X" is a required target and `Effect::Optional`. `.optional()` is "up to one target".
- "Discard a card. If you do, …" is mandatory: discard, then check it happened. Not `PayOrElse`.
- "If you don't [X] this way" means X didn't happen, not the other branch of the condition that allowed it.
- "Put all [quality] cards revealed this way into your hand" leaves nothing to choose: move them, don't offer `ChooseCards`.
- "You may cast a [kind of] spell from [a zone]" is one decision (608.2g): `Effect::may_cast(Objects::Matching(<every card there>), free).casting_spells(<the kind>)`. A choice of card before it asks twice, and a filter on the card misses its other face, half or Adventure (601.3). When the text chooses, exiles or targets a card first and then says "you may cast it", those are two.
- "You may draw a card. If you do, discard a card" is `may_draw_then_discard()`.
- "Do this only once each turn": `DoneOnceThisTurn` goes in the cost's `then`, not in an `Optional` around the cost (603.2h).
- "Untap a land" chooses among tapped ones: `.tapped(true)`. A player can't choose what would do nothing (608.2d). The engine doesn't offer a "you may" that starts by removing counters that aren't there, or milling more cards than there are.
- "Remove up to N counters" is `RemoveUpToCounters`. `RemoveCountersOfAnyKind` removes exactly N.

How often it triggers
- "Your second main phase" is the postcombat main phase with `EventPredicate::Nth(1)`: an additional combat phase brings another one.
- "One or more counters are put on a creature" triggers once per creature (`Trigger::counters_put`).
- "Deals combat damage", to anything, triggers once with the total (`SourceDealtDamage`).
- "One or more creatures deal combat damage to a player" counts the creatures in `EventAmount`. The damage they dealt together is `Amount::SumEvents` over `Window::ThisStep`.
- "Is dealt damage" triggers once for simultaneous damage (`Trigger::dealt_damage`, `player_dealt_damage`). "Whenever a source deals damage to X" is per source.

Effects
- "Each player searches [or puts a card] ..." is `Effect::each_player_finds`, or `each_player_may_find`: a `ForEachPlayer` of a search moves the first player's card before the second one searches (608.2e, 701.23i).
- "Each player discards their hand, then draws that many": everyone discards, then everyone draws (608.2e). Two instructions, not a `ForEachPlayer` of both.
- "Destroyed this way" is `EventKind::Destroyed`, not what was put into a graveyard: a card may go elsewhere.
- "Each player may [effect]" is `Effect::EachPlayerMay`: with `ForEachPlayer` and `Optional`, the first player acts before the second decides (608.2e). "Each player may search their library" isn't: each searches before the next decides, and the cards move together (`each_player_may_find`; Veteran Explorer's and Borderland Explorer's rulings).
- "Attacks this turn if able" is one attack (`Restriction::attacks_this_turn_if_able()`), not `AttacksEachCombatIfAble` (508.1d).
- "Each opponent loses N life" is `drain` or `lose`, never damage (119.3): "deals 1 damage to each opponent and you gain 1 life" is `ping_each_opponent_and_gain`.
- "Artifact creature" is `.with(Predicate::Type(..))` after `creature()`: `with_type` twice is "artifact or creature".
- "Doesn't untap" and "can't block" effects that change the rules also cover permanents that arrive later (611.2c).
- "Was dealt damage this turn" is `.was_dealt_damage_this_turn()`, "dealt damage this turn" `.that_dealt_damage_this_turn()`.
- A keyword gained with no duration lasts (611.2a): `gains_keyword_indefinitely`.
- "It" in an Aura's or Equipment's trigger is the creature the trigger was about (`Objects::Triggering`), not whatever it's attached to by then (608.2k).
- "Creatures that player controls don't untap" is a rule for that player and covers later arrivals, too: copy Misstep. "Those creatures" are locked in.
- "Becomes a 3/3 Turtle artifact creature" replaces its creature types (`set_subtypes`). "In addition to its other types" and "it's still a land" add (205.1b).
- "Deals damage to each player equal to [their number]" is one event: copy Wing Storm, not `ForEachPlayer`.
- What a cost sacrificed, as it was on the battlefield, is `PermanentsPaidForCost`; its cards now are `PaidForCost`. "The cards revealed this way" of a `RevealUntil` are `Name::ALL_REVEALED`: its own name is the card found.
- "Damage prevented this way", in a `DamageShield`'s `then`, is `Amount::EventAmount`. `PreventedThisWay` is for static abilities.
- "[Type] spells you cast have [ability]" is `SpellsYouCastHave`: `GrantAbility` doesn't reach a spell's cost.
- `LibraryPosition::Shuffled` shuffles: no `Effect::Shuffle` after it, or "whenever a player shuffles" triggers twice (701.24d).
- "As long as [a card] has flying, this has flying. The same is true for … hexproof" is `StaticAbility::has_keyword_abilities_of` (in an effect, `add_abilities_of`), not a condition per keyword: "hexproof from white" is gained as it is (702.11d).
- A choice of Auras to put onto the battlefield needs `.could_enter_battlefield(ControllerFilter::You)`: one with nothing to enchant can't be chosen (303.4g).
- `Effect::pump` reaches a noncreature Vehicle too, and shows once it's a creature (208.3a). Its power on the battlefield is `characteristics(id).power`; `power(id)` is `None` there.
- "Whenever this creature or another creature dies" is `permanent().any_of([attached_self(), creature().other()])`: this one counts whatever it is by then.
- "Play a card from exile" isn't a copy cast from there: `.represented_by_card()`. "Cast a spell from exile" is.
- "A land card is put into your graveyard from anywhere" isn't a token or a copy of a spell either: `.represented_by_card()`.
- "Return it to the battlefield. It's a [type]" is `Effect::EntersWith`, before it's put there: it enters that way (611.2e). "It becomes a [type]" is a change after.
- "Onto the battlefield with a counter" is `PutOntoBattlefield { counters, .. }`, not `PutCounters` after.
- "Search your library" is `Effect::search_library(filter, max, destination)`. Searching another player's is `ChooseCards` from `CardSource::LibraryOf(player)`.
- "Sacrifice a creature" in an effect is `Effect::PlayerSacrifices`, not a choice followed by `Effect::sacrifice`: that offers creatures that can't be sacrificed.
- "Destroy it and all …" is one `Effect::Destroy` over `any_of(..)`: two in a row are two events.
- "[Do this to] target X. If this spell was kicked, [do it to] another target X" is two instructions, one after the other (608.2c). "Any number of targets" is one.
- "If a land card was milled this way" looks at every card milled, wherever it went (701.17c-d). Putting a revealed card into a graveyard isn't milling.
- "If this creature was kicked, it enters with [counters] and with [ability]" is `enters_kicked_with(..)`: the ability lasts until it leaves.
- A graveyard ability's "if this card is in your graveyard" is checked again as it resolves (603.4).
- Returning an Aura "attached to a creature you control" chooses from `creature().you_control().attachable_by(i)`.
- "Each creature that crewed it this turn" is `Quantity::CreaturesThatCrewedIt`.
- "If you cast it" is `Condition::YouCastIt`; "if it was cast" is `WasCast`, whoever did. They differ for a spell whose control changed on the stack.
- A copy wasn't cast: "cast from …" is `All([WasCast, …])`, and "another spell you've cast this turn" is `EventFilter::cast(Who::You, spell().other())`.

Tests
- Modes are given in printed order.
- "Distribute N counters among up to N targets" is a target list where a repeated target gets that many.
- `Effect::damage(amount, target)`: swapped, it still compiles.
