//! Rules-conformance suite for keyword actions (rule 701), written from the
//! Comprehensive Rules text with test cards built here: what each action
//! does, what "can't" stops and what simply does nothing, actions on
//! objects that left or changed, and the counting of what an action
//! actually did ("for each ... this way"). Behaviour already tested
//! elsewhere (`rules_keyword_actions`, `rules_replacement`,
//! `rules_double_faced`, `rules_face_down`, `rules_dungeons`, ...) isn't
//! repeated here.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

fn id(name: &str) -> OracleId {
    OracleId::new(format!("test-actions-{name}"))
}

/// A vanilla creature costing {0}.
fn creature(name: &str, power: i32, toughness: i32) -> CardDefinition {
    CardDefinition::creature(id(name), name, "{0}", &["Beast"], power, toughness)
}

/// A free instant: `targets`, `effect`.
fn instant(name: &str, targets: Vec<TargetSpec>, effect: Effect) -> CardDefinition {
    CardDefinition::instant(id(name), name, "{0}").spell(targets, effect)
}

/// A free artifact with "`trigger`, `effect`".
fn trigger_artifact(name: &str, trigger: Trigger, effect: Effect) -> CardDefinition {
    CardDefinition::artifact(id(name), name, "{0}")
        .with_ability(Ability::triggered(trigger, vec![], effect).with_text("Do it."))
}

/// A free ability: "{0}: `effect`".
fn free_ability(effect: Effect) -> Ability {
    Ability::activated(vec![], vec![], effect).with_text("Do it.")
}

/// Casts the card named `name` from `player`'s hand for free.
fn cast_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    let card = s
        .find_in_hand_named(player, name)
        .unwrap_or_else(|| panic!("{name} not in hand"));
    cast_from(s, player, card, targets, Payment::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// Casts and resolves the card named `name`.
fn resolve_named(s: &GameState, player: PlayerId, name: &str, targets: Vec<Target>) -> GameState {
    resolve_top(&cast_named(s, player, name, targets))
}

fn bf(s: &GameState, player: PlayerId, name: &str) -> ObjectId {
    s.find_on_battlefield_named(player, name)
        .unwrap_or_else(|| panic!("{name} not on the battlefield"))
}

fn named_on_battlefield(s: &GameState, name: &str) -> usize {
    s.permanents().filter(|o| o.card.name == name).count()
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn events_this_turn(s: &GameState, kind: EventKind) -> usize {
    s.history
        .this_turn
        .iter()
        .filter(|e| e.kind() == kind)
        .count()
}

/// "Draw a card for each [...] this way" (`Amount::named("done")`).
fn draw_that_many() -> Effect {
    Effect::DrawCards {
        player: PlayerRef::Controller,
        count: Amount::named("done"),
    }
}

// ----- 701.2 activate, 701.5 cast, 701.6 counter ----------------------------

/// Rules 701.2 / 701.2a: only an object's controller can activate its
/// activated ability, and activating puts it on the stack and pays its
/// costs.
#[test]
fn rule_701_2a_only_the_controller_activates_an_ability() {
    let relic = CardDefinition::artifact(id("relic"), "Relic", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{1}: You gain 1 life."),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, relic.clone())
        .permanent(P1, relic)
        .mana(P1, ManaType::Colorless, 1)
        .build();
    let theirs = bf(&s, P0, "Relic");
    let mine = bf(&s, P1, "Relic");
    assert!(
        activate(&s, P1, theirs, 0, vec![], Payment::from_pool()).is_err(),
        "P1 doesn't control P0's Relic"
    );
    let s = activate(&s, P1, mine, 0, vec![], Payment::from_pool()).unwrap();
    assert_eq!(s.stack.len(), 1, "on the stack");
    assert_eq!(s.player(P1).mana_pool.total(), 0, "its cost paid");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 21);
}

/// Rules 701.5 / 701.5a: casting takes the card from the zone it's in,
/// puts it on the stack and pays its costs.
#[test]
fn rule_701_5a_casting_puts_the_card_on_the_stack_and_pays_its_costs() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let card = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(s.player(P0).hand.is_empty(), "taken from the hand");
    assert_eq!(s.stack.len(), 1);
    assert_ne!(spell_at(&s, 0), card, "a new object on the stack (400.7)");
    assert_eq!(s.player(P0).mana_pool.total(), 0, "its cost paid");
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rule 701.5b: to cast a card is to cast it as a spell: a card an effect
/// lets its controller cast from exile is cast as a spell, so "whenever you
/// cast a spell" triggers.
#[test]
fn rule_701_5b_casting_a_card_from_exile_is_casting_a_spell() {
    let watcher = trigger_artifact(
        "cast-watcher",
        Trigger::casts(Who::You, ObjectFilter::spell()),
        Effect::gain_life(1),
    );
    let impulse = instant(
        "impulse",
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::may_cast(Objects::named("exiled"), false),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, impulse)
        .library(P0, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&resolve_named(&s, P0, "impulse", vec![]));
    assert_eq!(s.player(P0).life, 21, "the impulse itself was cast");
    let card = exiled(&s, &GRIZZLY_BEARS);
    let s = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.stack.len(), 2, "the Bears and the cast trigger");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P0).life, 22);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rules 701.6 / 701.6a / 701.6b: a countered spell is put into its
/// owner's graveyard and its controller gets no refund of the costs paid.
#[test]
fn rule_701_6b_a_countered_spell_refunds_no_costs() {
    let negate = instant("negate", vec![TargetSpec::spell()], Effect::counter(0));
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .card_in_hand(P0, negate)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = resolve_named(&s, P0, "negate", vec![Target::Object(bears)]);
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).mana_pool.total(), 0, "no mana back");
}

// ----- 701.7 create ----------------------------------------------------------

fn wolf_token() -> CardDefinition {
    CardDefinition::creature_token("Wolf", &[Color::Green], &["Wolf"], 2, 2)
}

fn relic_token() -> CardDefinition {
    CardDefinition::artifact_token("Relic Token", &[])
}

/// Rules 701.7 / 701.7a: creating tokens puts the number of tokens with the
/// characteristics specified onto the battlefield.
#[test]
fn rule_701_7a_creating_puts_that_many_tokens_onto_the_battlefield() {
    let spell = instant(
        "make-wolves",
        vec![],
        Effect::create_tokens(wolf_token(), 2),
    );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let s = resolve_named(&s, P0, "make-wolves", vec![]);
    let wolves: Vec<&GameObject> = s
        .permanents()
        .filter(|o| o.card.name == "Wolf Token")
        .collect();
    assert_eq!(wolves.len(), 2);
    for wolf in wolves {
        assert!(wolf.card.is_token);
        assert_eq!(wolf.controller, P0);
        assert_eq!((s.power(wolf.id), s.toughness(wolf.id)), (Some(2), Some(2)));
    }
}

/// "Each noncreature artifact is an artifact creature with power and
/// toughness each equal to its mana value" (March of the Machines).
fn artifacts_are_creatures() -> CardDefinition {
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::enchantment(id("march"), "March", "{0}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt_amounts: Some((mana_value(), mana_value())),
                ..Default::default()
            },
        },
    ))
}

/// Rule 701.7b: a replacement effect that applies to a token being created
/// applies before continuous effects that would modify the token: "if one
/// or more creature tokens would be created, twice that many are created
/// instead" doesn't see an artifact token that only an effect makes a
/// creature.
#[test]
fn rule_701_7b_replacing_creation_ignores_continuous_effects() {
    let doubler = CardDefinition::enchantment(id("doubler"), "Doubler", "{0}").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::TokensCreated {
                by: Who::You,
                what: Some(ObjectFilter::creature()),
            },
            instead: Instead::Double,
        }),
    );
    let spell = instant(
        "make-relic",
        vec![],
        Effect::create_tokens(relic_token(), 1),
    );
    let wolves = instant("make-wolf", vec![], Effect::create_tokens(wolf_token(), 1));
    let s = Scenario::new()
        .permanent(P0, doubler)
        .permanent(P0, artifacts_are_creatures())
        .card_in_hand(P0, spell)
        .card_in_hand(P0, wolves)
        .build();
    let s = resolve_named(&s, P0, "make-relic", vec![]);
    assert_eq!(
        events_this_turn(&s, EventKind::Entered),
        1,
        "one artifact token: not a creature token as it's created"
    );
    let s = resolve_named(&s, P0, "make-wolf", vec![]);
    assert_eq!(
        named_on_battlefield(&s, "Wolf Token"),
        2,
        "a creature token doubles"
    );
}

/// Rule 701.7b: a replacement effect that applies to a token entering the
/// battlefield applies after continuous effects that modify it: "each
/// creature you control enters with an additional +1/+1 counter" sees an
/// artifact token that an effect makes a 0/0 creature, which survives.
#[test]
fn rule_701_7b_replacing_entering_sees_continuous_effects() {
    let grower = CardDefinition::enchantment(id("grower"), "Grower", "{0}").with_ability(
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::creature().you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }),
    );
    let spell = instant(
        "make-relic",
        vec![],
        Effect::create_tokens(relic_token(), 1),
    );
    let s = Scenario::new()
        .permanent(P0, grower)
        .permanent(P0, artifacts_are_creatures())
        .card_in_hand(P0, spell)
        .build();
    let s = resolve_named(&s, P0, "make-relic", vec![]);
    let relic = bf(&s, P0, "Relic Token");
    assert_eq!(plus_counters(&s, relic), 1);
    assert_eq!((s.power(relic), s.toughness(relic)), (Some(1), Some(1)));
}

// ----- 701.8 destroy, 701.19 regenerate --------------------------------------

fn murder() -> CardDefinition {
    instant(
        "murder",
        vec![TargetSpec::creature()],
        Effect::Destroy(Objects::Target(0)),
    )
}

/// Rules 701.8 / 701.8a / 702.12b: destroying moves a permanent to its
/// owner's graveyard, but an indestructible permanent isn't destroyed: it
/// stays, and nothing was destroyed.
#[test]
fn rule_701_8a_an_indestructible_permanent_isnt_destroyed() {
    let s = Scenario::new()
        .permanent(
            P1,
            creature("Wall", 0, 4).with_keywords(&[Keyword::Indestructible]),
        )
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P0, murder())
        .card_in_hand(P0, murder())
        .build();
    let wall = bf(&s, P1, "Wall");
    let s = resolve_named(&s, P0, "murder", vec![Target::Object(wall)]);
    assert!(s.object(wall).is_some_and(|o| o.is_on_battlefield()));
    assert_eq!(events_this_turn(&s, EventKind::Destroyed), 0);
    let bear = bf(&s, P1, "Bear");
    let s = resolve_named(&s, P0, "murder", vec![Target::Object(bear)]);
    assert!(s.find_in_graveyard_named(P1, "Bear").is_some());
    assert_eq!(events_this_turn(&s, EventKind::Destroyed), 1);
}

/// Rules 701.8a / 603.2: a destruction records the controller of the spell
/// or ability that destroyed the permanent ("destroyed this turn by a
/// spell or ability an opponent controlled",
/// `EventPredicate::CauseControlledBy`); one by a state-based action
/// (701.8b) has no cause.
#[test]
fn rule_701_8a_a_destruction_records_who_caused_it() {
    let shatter = || {
        instant(
            "shatter",
            vec![TargetSpec::permanent()],
            Effect::Destroy(Objects::Target(0)),
        )
    };
    let by_opponent = |who| {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::Destroyed)
                .with(EventPredicate::Player(Who::You))
                .with(EventPredicate::CauseControlledBy(who)),
        )
    };
    let check = instant(
        "check",
        vec![],
        Effect::seq(vec![
            Effect::when(by_opponent(Who::Opponent), Effect::gain_life(1)),
            Effect::when(by_opponent(Who::You), Effect::gain_life(10)),
        ]),
    );
    let s = Scenario::new()
        .permanent(P1, CardDefinition::artifact(id("relic"), "Relic", "{0}"))
        .card_in_hand(P0, shatter())
        .card_in_hand(P1, check.clone())
        .build();
    let relic = bf(&s, P1, "Relic");
    let s = resolve_named(&s, P0, "shatter", vec![Target::Object(relic)]);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_named(&s, P1, "check", vec![]);
    assert_eq!(s.player(P1).life, 21, "by an opponent's spell");

    // Lethal damage: a state-based action, no cause.
    let s = Scenario::new()
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(
            P0,
            instant("bolt", vec![TargetSpec::creature()], Effect::damage(3, 0)),
        )
        .card_in_hand(P1, check)
        .build();
    let bear = bf(&s, P1, "Bear");
    let s = resolve_named(&s, P0, "bolt", vec![Target::Object(bear)]);
    assert!(s.find_in_graveyard_named(P1, "Bear").is_some());
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let s = resolve_named(&s, P1, "check", vec![]);
    assert_eq!(s.player(P1).life, 20);
}

fn regenerator() -> CardDefinition {
    creature("Skeleton", 1, 1).with_ability(free_ability(Effect::regenerate(Objects::This)))
}

/// Rules 701.8c / 701.19 / 701.19a: a regeneration shield replaces a
/// destruction by an effect: the permanent stays (the same object), is
/// tapped, and wasn't destroyed; the shield is used up.
#[test]
fn rule_701_8c_regeneration_replaces_a_destroy_effect() {
    let s = Scenario::new()
        .permanent(P0, regenerator())
        .card_in_hand(P0, murder())
        .card_in_hand(P0, murder())
        .build();
    let skel = bf(&s, P0, "Skeleton");
    let s = resolve_top(&activate(&s, P0, skel, 0, vec![], Payment::default()).unwrap());
    let s = resolve_named(&s, P0, "murder", vec![Target::Object(skel)]);
    let o = s.object(skel).expect("regenerated: the same object");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(events_this_turn(&s, EventKind::Destroyed), 0);
    let s = resolve_named(&s, P0, "murder", vec![Target::Object(skel)]);
    assert!(
        s.find_in_graveyard_named(P0, "Skeleton").is_some(),
        "the shield was used up"
    );
}

/// Rule 701.19a: a regeneration shield protects the permanent "the next
/// time it would be destroyed this turn": unused, it's gone in the next
/// turn.
#[test]
fn rule_701_19a_an_unused_regeneration_shield_ends_with_the_turn() {
    let s = Scenario::new()
        .permanent(P0, regenerator())
        .card_in_hand(P1, murder())
        .build();
    let skel = bf(&s, P0, "Skeleton");
    let s = resolve_top(&activate(&s, P0, skel, 0, vec![], Payment::default()).unwrap());
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority == Some(P1));
    let s = resolve_named(&s, P1, "murder", vec![Target::Object(skel)]);
    assert!(s.find_in_graveyard_named(P0, "Skeleton").is_some());
}

/// Rule 701.19b: "if this creature would be destroyed, regenerate it"
/// (Mossbridge Troll) replaces each destruction, with no shield used up:
/// damage is removed, it's tapped and it isn't destroyed, again and again.
#[test]
fn rule_701_19b_regeneration_from_a_static_ability_each_time() {
    let s = Scenario::new()
        .battlefield(P0, &[MOSSBRIDGE_TROLL])
        .card_in_hand(P1, murder())
        .card_in_hand(P1, murder())
        .active_player(P1)
        .build();
    let troll = s.find_on_battlefield(P0, &MOSSBRIDGE_TROLL).unwrap();
    let s = resolve_named(&s, P1, "murder", vec![Target::Object(troll)]);
    let o = s.object(troll).expect("regenerated: the same object");
    assert!(o.is_on_battlefield() && o.tapped);
    assert_eq!(events_this_turn(&s, EventKind::Destroyed), 0);
    let s = resolve_named(&s, P1, "murder", vec![Target::Object(troll)]);
    assert!(s.object(troll).is_some_and(|o| o.is_on_battlefield()));
}

/// Rules 701.19b / 701.19c: "can't be regenerated" stops a static
/// ability's regeneration too.
#[test]
fn rule_701_19c_cant_be_regenerated_stops_static_regeneration() {
    let wrath = instant(
        "wrath",
        vec![TargetSpec::creature()],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[MOSSBRIDGE_TROLL])
        .card_in_hand(P1, wrath)
        .active_player(P1)
        .build();
    let troll = s.find_on_battlefield(P0, &MOSSBRIDGE_TROLL).unwrap();
    let s = resolve_named(&s, P1, "wrath", vec![Target::Object(troll)]);
    assert!(s.find_in_graveyard(P0, &MOSSBRIDGE_TROLL).is_some());
}

/// Rules 701.19c / 701.8 / 704.3: a creature destroyed at the same time as
/// one whose ability says it can't be regenerated isn't: the ability still
/// applies, whichever of the two was there first, whether an effect or the
/// damage dealt to both destroys them, and whether what would regenerate it
/// is a shield or an ability of its own.
#[test]
fn rule_701_19c_by_the_ability_of_a_creature_destroyed_with_it() {
    let warden =
        creature("Warden", 2, 2).with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::CantBeRegenerated,
        }));
    let troll = creature("Troll", 2, 2).with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Destroyed {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::Regenerate,
    }));
    for all in [
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(ObjectFilter::creature()),
            amount: Amount::Fixed(3),
        },
    ] {
        for one in [regenerator(), troll.clone()] {
            for warden_first in [true, false] {
                let mut two = [warden.clone(), one.clone()];
                if !warden_first {
                    two.reverse();
                }
                let [first, second] = two;
                let s = Scenario::new()
                    .permanent(P0, first)
                    .permanent(P0, second)
                    .card_in_hand(P0, instant("all", vec![], all.clone()))
                    .build();
                let s = match s.find_on_battlefield_named(P0, "Skeleton") {
                    Some(skel) => {
                        resolve_top(&activate(&s, P0, skel, 0, vec![], Payment::default()).unwrap())
                    }
                    None => s,
                };
                let s = resolve_named(&s, P0, "all", vec![]);
                let there = s.permanents().count();
                assert_eq!(there, 0, "{} {warden_first} {all:?}", one.name);
            }
        }
    }
}

// ----- 701.9 discard, 701.10 double, 701.12 exchange, 701.13 exile ----------

/// Rules 701.9 / 701.9a / 701.9b: "discard two cards, then draw a card for
/// each card discarded this way" with one card in hand: the player
/// discards the one card they have (to the graveyard) and draws one.
#[test]
fn rule_701_9a_discarding_more_than_the_hand_counts_what_was_discarded() {
    let spell = instant(
        "loot",
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(2)),
            }
            .named("done"),
            draw_that_many(),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .hand(P0, &[GRIZZLY_BEARS])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_named(&s, P0, "loot", vec![]);
    let s = match &s.pending {
        Some(Decision::EffectChoice { .. }) => {
            let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
            choose(&s, P0, vec![bears])
        }
        _ => s,
    };
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).hand.len(), 1, "drew one");
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Rules 701.10 / 701.10e: doubling the counters of a kind on a permanent
/// gives it as many as it already has; doubling none gives none.
#[test]
fn rule_701_10e_doubling_counters_adds_as_many_as_there_are() {
    let spell = || {
        instant(
            "double-counters",
            vec![TargetSpec::creature()],
            Effect::DoubleCounters {
                on: Objects::Target(0),
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
    };
    let s = Scenario::new()
        .permanent(P0, creature("Hydra", 0, 0))
        .counters(P0, &id("Hydra"), CounterKind::PlusOnePlusOne, 3)
        .permanent(P0, creature("Bear", 2, 2))
        .card_in_hand(P0, spell())
        .card_in_hand(P0, spell())
        .build();
    let hydra = bf(&s, P0, "Hydra");
    let bear = bf(&s, P0, "Bear");
    let s = resolve_named(&s, P0, "double-counters", vec![Target::Object(hydra)]);
    assert_eq!(plus_counters(&s, hydra), 6);
    let s = resolve_named(&s, P0, "double-counters", vec![Target::Object(bear)]);
    assert_eq!(plus_counters(&s, bear), 0);
}

/// "If a creature you control would deal damage, it deals twice that much
/// damage instead."
fn damage_doubler(name: &str) -> CardDefinition {
    CardDefinition::enchantment(id(name), name, "{0}").with_ability(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::creature().you_control(),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Double,
        },
    ))
}

/// A creature with "{0}: This creature deals 2 damage to target player."
fn pinger(name: &str) -> CardDefinition {
    creature(name, 1, 1).with_ability(
        Ability::activated(vec![], vec![TargetSpec::player()], Effect::damage(2, 0))
            .with_text("Deal 2."),
    )
}

fn ping(s: &GameState, p: PlayerId, name: &str, at: PlayerId) -> GameState {
    let source = bf(s, p, name);
    resolve_top(
        &activate(
            s,
            p,
            source,
            0,
            vec![Target::Player(at)],
            Payment::default(),
        )
        .unwrap(),
    )
}

/// Rule 701.10g: doubling the damage a source would deal is a replacement
/// effect: it deals twice that much instead; two such effects double it
/// twice; another player's source is unaffected.
#[test]
fn rule_701_10g_doubling_damage_replaces_the_damage() {
    let base = Scenario::new()
        .permanent(P0, pinger("Pinger"))
        .permanent(P0, damage_doubler("Doubler A"));
    let s = ping(&base.clone().build(), P0, "Pinger", P1);
    assert_eq!(s.player(P1).life, 16, "2 doubled");
    let s = ping(
        &base.permanent(P0, damage_doubler("Doubler B")).build(),
        P0,
        "Pinger",
        P1,
    );
    assert_eq!(s.player(P1).life, 12, "2 doubled twice");
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P1, pinger("Their Pinger"))
        .permanent(P0, damage_doubler("Doubler A"))
        .build();
    let s = ping(&s, P1, "Their Pinger", P0);
    assert_eq!(s.player(P0).life, 18, "not P0's creature");
}

/// Rules 701.12 / 701.12a / 701.12c: exchanging life totals: each player
/// gains or loses the life needed to reach the other's former total, so
/// "whenever you gain life" triggers.
#[test]
fn rule_701_12c_exchanging_life_totals_gains_and_loses_life() {
    let spell = instant(
        "swap",
        vec![TargetSpec::player()],
        Effect::ExchangeLifeTotals {
            a: PlayerRef::Controller,
            b: PlayerRef::Target(0),
        },
    );
    let watcher = trigger_artifact(
        "gain-watcher",
        Trigger::gains_life(Who::You, false),
        Effect::draw(1),
    );
    let s = Scenario::new()
        .life(P0, 5)
        .life(P1, 12)
        .permanent(P0, watcher)
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST])
        .build();
    let s = resolve_named(&s, P0, "swap", vec![Target::Player(P1)]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (12, 5));
    assert_eq!(s.stack.len(), 1, "P0 gained life");
}

/// Rules 701.13 / 701.13a: to exile an object is to move it to exile from
/// wherever it is: a permanent and a card in a graveyard alike, each a new
/// object there.
#[test]
fn rule_701_13a_exile_moves_an_object_from_wherever_it_is() {
    let spell = instant(
        "banish",
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::card_in_graveyard()),
        ],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::exile(Objects::Target(1)),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P1, &[GRIZZLY_BEARS])
        .graveyard(P1, &[FOREST])
        .card_in_hand(P0, spell)
        .build();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let s = resolve_named(
        &s,
        P0,
        "banish",
        vec![Target::Object(bears), Target::Object(forest)],
    );
    exiled(&s, &GRIZZLY_BEARS);
    exiled(&s, &FOREST);
    assert!(s.object(bears).is_none() && s.object(forest).is_none());
}

// ----- 701.14 fight ----------------------------------------------------------

/// "Target creature you control fights target creature you don't control."
fn brawl() -> CardDefinition {
    instant(
        "brawl",
        vec![
            TargetSpec::object(ObjectFilter::creature().you_control()),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
        ],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}

/// Rules 701.14 / 701.14a / 701.14d: each fighting creature deals damage
/// equal to its power to the other, and that damage isn't combat damage.
#[test]
fn rule_701_14a_fighting_creatures_deal_noncombat_damage_to_each_other() {
    let s = Scenario::new()
        .permanent(P0, creature("Brute", 3, 5))
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P0, brawl())
        .build();
    let brute = bf(&s, P0, "Brute");
    let bear = bf(&s, P1, "Bear");
    let s = resolve_named(
        &s,
        P0,
        "brawl",
        vec![Target::Object(brute), Target::Object(bear)],
    );
    assert_eq!(s.object(brute).unwrap().damage, 2);
    assert!(s.find_in_graveyard_named(P1, "Bear").is_some());
    let damage: Vec<(i32, bool)> = s
        .history
        .this_turn
        .iter()
        .filter_map(|e| match e {
            GameEvent::DamageDealt { amount, combat, .. } => Some((*amount, *combat)),
            _ => None,
        })
        .collect();
    assert_eq!(damage.len(), 2);
    assert!(damage.iter().all(|(_, combat)| !combat), "{damage:?}");
}

/// Rule 701.14a: "whenever a creature you control fights" triggers for each
/// fighting creature (`GameEvent::Fought`), about the one you control, even
/// when it's dealt no damage; a fight that doesn't happen (701.14b) doesn't
/// trigger it.
#[test]
fn rule_701_14a_whenever_a_creature_you_control_fights() {
    let regent = creature("Regent", 4, 5).with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Fought).object(ObjectFilter::creature().you_control()),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a creature you control fights, put two +1/+1 counters on it."),
    );
    let s = Scenario::new()
        .permanent(P0, regent)
        .permanent(P0, creature("Brute", 3, 5))
        .permanent(P1, creature("Wall", 0, 4))
        .card_in_hand(P0, brawl())
        .build();
    let brute = bf(&s, P0, "Brute");
    let wall = bf(&s, P1, "Wall");
    let s = cast_named(
        &s,
        P0,
        "brawl",
        vec![Target::Object(brute), Target::Object(wall)],
    );
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "one trigger: only the Brute is yours");
    let s = resolve_top(&s);
    assert_eq!(
        s.object(brute)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        s.object(brute).unwrap().damage,
        0,
        "fought, dealt no damage"
    );
}

/// Rule 701.14b: if one of the creatures instructed to fight is no longer
/// on the battlefield, neither fights or deals damage.
#[test]
fn rule_701_14b_a_creature_that_left_doesnt_fight_and_neither_does_the_other() {
    let bolt = instant("bolt", vec![TargetSpec::creature()], Effect::damage(3, 0));
    let s = Scenario::new()
        .permanent(P0, creature("Brute", 3, 3))
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P0, brawl())
        .card_in_hand(P0, bolt)
        .build();
    let brute = bf(&s, P0, "Brute");
    let bear = bf(&s, P1, "Bear");
    let s = cast_named(
        &s,
        P0,
        "brawl",
        vec![Target::Object(brute), Target::Object(bear)],
    );
    let s = resolve_top(&cast_named(&s, P0, "bolt", vec![Target::Object(brute)]));
    assert!(s.find_in_graveyard_named(P0, "Brute").is_some());
    let s = resolve_top(&s);
    assert_eq!(
        s.object(bear).unwrap().damage,
        0,
        "the Bear isn't dealt damage"
    );
}

/// Rule 701.14b: if one of the creatures is an illegal target for the
/// resolving spell that instructs them to fight, neither fights: the spell
/// resolves for its legal target, which deals and is dealt no damage.
#[test]
fn rule_701_14b_an_illegal_target_doesnt_fight_and_neither_does_the_other() {
    let veil = instant(
        "veil",
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
    );
    let s = Scenario::new()
        .permanent(P0, creature("Brute", 3, 3))
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P0, brawl())
        .card_in_hand(P0, veil)
        .build();
    let brute = bf(&s, P0, "Brute");
    let bear = bf(&s, P1, "Bear");
    let s = cast_named(
        &s,
        P0,
        "brawl",
        vec![Target::Object(brute), Target::Object(bear)],
    );
    let s = resolve_top(&cast_named(&s, P0, "veil", vec![Target::Object(bear)]));
    let s = resolve_top(&s);
    assert_eq!(s.object(bear).unwrap().damage, 0);
    assert_eq!(s.object(brute).unwrap().damage, 0, "the Bear didn't fight");
}

/// Rule 701.14c: a creature that fights itself deals damage to itself
/// equal to twice its power.
#[test]
fn rule_701_14c_a_creature_fighting_itself_takes_twice_its_power() {
    let spell = instant(
        "self-brawl",
        vec![TargetSpec::creature()],
        Effect::Fight {
            a: Objects::Target(0),
            b: Objects::Target(0),
        },
    );
    let s = Scenario::new()
        .permanent(P0, creature("Brute", 3, 7))
        .card_in_hand(P0, spell)
        .build();
    let brute = bf(&s, P0, "Brute");
    let s = resolve_named(&s, P0, "self-brawl", vec![Target::Object(brute)]);
    assert_eq!(s.object(brute).unwrap().damage, 6);
}

// ----- 701.16 investigate, 701.17 mill, 701.18 play, 701.20 reveal ----------

/// Rules 701.16 / 701.16a: each investigate creates a Clue token.
#[test]
fn rule_701_16a_investigating_twice_creates_two_clues() {
    let spell = instant(
        "investigate-twice",
        vec![],
        Effect::seq(vec![Effect::investigate(), Effect::investigate()]),
    );
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let s = resolve_named(&s, P0, "investigate-twice", vec![]);
    assert_eq!(named_on_battlefield(&s, "Clue Token"), 2);
}

/// Rules 701.17 / 701.17a / 701.17b: instructed to mill more cards than
/// their library holds, a player mills as many as possible (and doesn't
/// lose for it); "for each card milled this way" counts those.
#[test]
fn rule_701_17b_milling_more_than_the_library_mills_what_there_is() {
    let spell = instant(
        "mill-five",
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(5),
            }
            .named("milled"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("milled"),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let s = resolve_named(&s, P0, "mill-five", vec![]);
    assert!(s.player(P0).library.is_empty());
    assert_eq!(s.player(P0).graveyard.len(), 3, "two cards and the spell");
    assert_eq!(s.player(P0).life, 22);
    assert_eq!(s.status, GameStatus::InProgress);
}

/// Rules 701.18 / 701.18a / 701.18b: to play a card is to play it as a land
/// or cast it as a spell: a land an effect lets its controller play from
/// exile is played as their land for the turn.
#[test]
fn rule_701_18b_playing_a_land_card_from_exile_is_the_land_play() {
    let spell = instant(
        "future-sight",
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: Default::default(),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .hand(P0, &[ISLAND])
        .library(P0, &[FOREST])
        .build();
    let s = resolve_named(&s, P0, "future-sight", vec![]);
    let forest = exiled(&s, &FOREST);
    let s = act(&s, GameAction::play_land(P0, forest).build());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
    assert_eq!(s.lands_played_this_turn(P0), 1);
    let island = s.find_in_hand(P0, &ISLAND).unwrap();
    assert!(
        apply(
            &s,
            GameAction::play_land(P0, island).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "the land play is used"
    );
}

/// Rules 701.20 / 701.20a / 701.20b: revealing a card doesn't move it: it
/// stays in the hand as the same object.
#[test]
fn rule_701_20b_a_revealed_card_stays_where_it_is() {
    let spell = instant(
        "show",
        vec![],
        Effect::Reveal(Objects::Matching(ObjectFilter::card_in_hand().you_own())),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .hand(P0, &[GRIZZLY_BEARS])
        .build();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_named(&s, P0, "show", vec![]);
    assert_eq!(s.find_in_hand(P0, &GRIZZLY_BEARS), Some(bears));
}

// ----- 701.21 sacrifice, 701.22 scry, 701.24 shuffle, 701.25 surveil -------

/// Rules 701.21 / 701.21a: sacrificing doesn't destroy: an indestructible
/// creature or one with a regeneration shield is sacrificed all the same,
/// and "for each creature sacrificed this way" counts them.
#[test]
fn rule_701_21a_sacrificing_isnt_destroying() {
    let spell = instant(
        "offering",
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(2),
            }
            .named("done"),
            draw_that_many(),
        ]),
    );
    let s = Scenario::new()
        .permanent(
            P0,
            creature("Wall", 0, 4).with_keywords(&[Keyword::Indestructible]),
        )
        .permanent(P0, regenerator())
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST, ISLAND, FOREST])
        .build();
    let skel = bf(&s, P0, "Skeleton");
    let s = resolve_top(&activate(&s, P0, skel, 0, vec![], Payment::default()).unwrap());
    let s = resolve_named(&s, P0, "offering", vec![]);
    let s = match &s.pending {
        Some(Decision::EffectChoice { .. }) => {
            let wall = bf(&s, P0, "Wall");
            let skel = bf(&s, P0, "Skeleton");
            choose(&s, P0, vec![wall, skel])
        }
        _ => s,
    };
    assert!(s.find_in_graveyard_named(P0, "Wall").is_some());
    assert!(s.find_in_graveyard_named(P0, "Skeleton").is_some());
    assert_eq!(events_this_turn(&s, EventKind::Destroyed), 0);
    assert_eq!(s.player(P0).hand.len(), 2, "two sacrificed this way");
}

/// Rules 701.22 / 701.22b: scry 0 is no scry: nothing to decide, and
/// "whenever you scry" doesn't trigger (scry 1 does).
#[test]
fn rule_701_22b_scry_0_is_no_scry_event() {
    let scry = |name: &str, n: i32| instant(name, vec![], Effect::scry(n));
    let watcher = trigger_artifact(
        "scry-watcher",
        Trigger::scries(Who::You),
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, scry("scry-0", 0))
        .card_in_hand(P0, scry("scry-1", 1))
        .library(P0, &[FOREST])
        .build();
    let s = resolve_named(&s, P0, "scry-0", vec![]);
    assert!(s.pending.is_none() && s.stack.is_empty(), "{:?}", s.pending);
    assert_eq!(events_this_turn(&s, EventKind::Scried), 0);
    let s = keep_all(&resolve_named(&s, P0, "scry-1", vec![]));
    assert_eq!(s.stack.len(), 1, "scry 1 triggers");
}

/// "If this would be put into a graveyard from anywhere, shuffle it into
/// its owner's library instead."
fn shuffler(name: &str) -> CardDefinition {
    creature(name, 2, 2).with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::ShuffleIntoLibrary,
    }))
}

/// Rules 701.24 / 701.24f: when two effects shuffle a library at the same
/// time, "whenever you shuffle your library" triggers once for each.
#[test]
fn rule_701_24f_simultaneous_shuffles_each_trigger() {
    let wrath = instant(
        "wrath",
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let watcher = trigger_artifact(
        "shuffle-watcher",
        Trigger::shuffles(Who::You),
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent(P0, shuffler("Colossus A"))
        .permanent(P0, shuffler("Colossus B"))
        .card_in_hand(P0, wrath)
        .library(P0, &[FOREST])
        .build();
    let s = resolve_named(&s, P0, "wrath", vec![]);
    assert_eq!(s.player(P0).library.len(), 3);
    assert_eq!(s.stack.len(), 2, "two shuffles, two triggers");
}

/// Rules 701.25 / 701.25a / 701.25d: surveilling more cards than the
/// library holds looks at what there is, and "whenever you surveil" still
/// triggers.
#[test]
fn rule_701_25a_surveilling_more_than_the_library_holds() {
    let spell = instant("surveil-2", vec![], Effect::surveil(2));
    let watcher = trigger_artifact(
        "surveil-watcher",
        Trigger::surveils(Who::You),
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST])
        .build();
    let s = resolve_named(&s, P0, "surveil-2", vec![]);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.stack.len(), 1, "the surveil trigger");
}

// ----- 701.26 tap and untap, 701.27 transform --------------------------------

/// Rules 701.26 / 701.26a / 701.26b: only an untapped permanent can be
/// tapped and only a tapped one untapped: tapping a tapped creature isn't
/// tapping it ("whenever a creature becomes tapped" doesn't trigger), nor
/// is untapping an untapped one untapping it.
#[test]
fn rule_701_26a_tapping_a_tapped_permanent_does_nothing() {
    let tap = |name: &str| {
        instant(
            name,
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
    };
    let untap = instant(
        "untap",
        vec![TargetSpec::creature()],
        Effect::Untap(Objects::Target(0)),
    );
    let watcher = trigger_artifact(
        "tap-watcher",
        Trigger::becomes_tapped(ObjectFilter::creature()),
        Effect::gain_life(1),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .permanent_tapped(P1, creature("Sleeper", 1, 1))
        .permanent(P1, creature("Bear", 2, 2))
        .card_in_hand(P0, tap("tap-sleeper"))
        .card_in_hand(P0, tap("tap-bear"))
        .card_in_hand(P0, untap)
        .build();
    let sleeper = bf(&s, P1, "Sleeper");
    let bear = bf(&s, P1, "Bear");
    let s = resolve_named(&s, P0, "tap-sleeper", vec![Target::Object(sleeper)]);
    assert!(s.stack.is_empty(), "already tapped: no trigger");
    let s = resolve_named(&s, P0, "untap", vec![Target::Object(bear)]);
    assert_eq!(
        events_this_turn(&s, EventKind::Untapped),
        0,
        "it was untapped already"
    );
    let s = resolve_named(&s, P0, "tap-bear", vec![Target::Object(bear)]);
    assert_eq!(s.stack.len(), 1, "the Bear became tapped");
}

/// Rules 701.27 / 701.27b: transforming isn't turning face up: "whenever a
/// permanent is turned face up" doesn't trigger when one transforms, while
/// "whenever a permanent transforms" does.
#[test]
fn rule_701_27b_transforming_isnt_turning_face_up() {
    let front = creature("Werewolf Front", 2, 2)
        .with_ability(free_ability(Effect::Transform(Objects::This)))
        .with_back_face(creature("Werewolf Back", 4, 4));
    let face_up = trigger_artifact(
        "face-up-watcher",
        Trigger::On(EventFilter::new(EventKind::TurnedFaceUp)),
        Effect::gain_life(1),
    );
    let transformed = trigger_artifact(
        "transform-watcher",
        Trigger::On(EventFilter::new(EventKind::Transformed)),
        Effect::draw(1),
    );
    let s = Scenario::new()
        .permanent(P0, front)
        .permanent(P0, face_up)
        .permanent(P0, transformed)
        .library(P0, &[FOREST])
        .build();
    let wolf = bf(&s, P0, "Werewolf Front");
    let s = resolve_top(&activate(&s, P0, wolf, 0, vec![], Payment::default()).unwrap());
    assert_eq!(s.power(wolf), Some(4), "transformed");
    assert_eq!(s.stack.len(), 1, "only the transform trigger");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- 701.40 manifest, 701.58 cloak -----------------------------------------

fn morph_beast() -> CardDefinition {
    CardDefinition::creature(id("morph"), "Morph Beast", "{4}{G}", &["Beast"], 5, 5)
        .with_ability(Ability::morph("{1}{G}"))
}

fn disguise_elf() -> CardDefinition {
    CardDefinition::creature(id("disguise"), "Disguise Elf", "{2}{G}", &["Elf"], 3, 3)
        .with_ability(Ability::disguise("{G}"))
}

/// Casts a free sorcery doing `effect` (here, manifesting or cloaking) with
/// `library` as P0's library; `extra` adds to the scenario. Returns the
/// state and P0's face-down permanents, in the order they entered.
fn face_down_from_library(
    effect: Effect,
    library: Vec<CardDefinition>,
    extra: impl FnOnce(Scenario) -> Scenario,
) -> (GameState, Vec<ObjectId>) {
    let mut scenario = Scenario::new().card_in_hand(P0, instant("put-face-down", vec![], effect));
    for card in library {
        scenario = scenario.card_in_library(P0, card);
    }
    let s = resolve_named(&extra(scenario).build(), P0, "put-face-down", vec![]);
    let face_down = s
        .battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().face_down)
        .collect();
    (s, face_down)
}

fn turn_up(s: &GameState, id: ObjectId, payment: Payment) -> Result<GameState, InvalidAction> {
    apply(
        s,
        GameAction::turn_face_up(P0, id).payment(payment).build(),
        &ApplyFlags::NONE,
    )
}

fn alternative(how: AlternativeCost) -> Payment {
    Payment {
        alternative: Some(how),
        ..Payment::from_pool()
    }
}

fn green(n: u32) -> impl FnOnce(Scenario) -> Scenario {
    move |sc| sc.mana(P0, ManaType::Green, n)
}

/// Rules 701.40 / 701.40c: a manifested card with morph may be turned face
/// up for its morph cost, or for its mana cost as any manifested creature
/// card.
#[test]
fn rule_701_40c_a_manifested_morph_card_turns_up_either_way() {
    let (s, down) = face_down_from_library(Effect::manifest_top(1), vec![morph_beast()], green(5));
    let by_morph = turn_up(&s, down[0], alternative(AlternativeCost::Morph)).unwrap();
    assert!(!by_morph.object(down[0]).unwrap().face_down);
    assert_eq!(by_morph.player(P0).mana_pool.total(), 3, "{{1}}{{G}} paid");
    let by_mana_cost = turn_up(&s, down[0], Payment::from_pool()).unwrap();
    assert!(!by_mana_cost.object(down[0]).unwrap().face_down);
    assert_eq!(
        by_mana_cost.player(P0).mana_pool.total(),
        0,
        "{{4}}{{G}} paid"
    );
}

/// Rule 701.40d: a manifested card with disguise may be turned face up for
/// its disguise cost.
#[test]
fn rule_701_40d_a_manifested_disguise_card_turns_up_for_its_disguise_cost() {
    let (s, down) = face_down_from_library(Effect::manifest_top(1), vec![disguise_elf()], green(1));
    let s = turn_up(&s, down[0], alternative(AlternativeCost::Disguise)).unwrap();
    assert!(!s.object(down[0]).unwrap().face_down);
    assert_eq!(s.characteristics(down[0]).unwrap().name, "Disguise Elf");
}

/// Rules 701.40e / 701.40h / 708.2: manifesting several cards from a
/// library manifests them one at a time, the top card first, each a
/// face-down 2/2 creature with no name.
#[test]
fn rule_701_40e_several_cards_are_manifested_one_at_a_time() {
    let (s, down) = face_down_from_library(
        Effect::manifest_top(2),
        vec![creature("First", 1, 1), creature("Second", 1, 1)],
        |sc| sc,
    );
    let names: Vec<String> = down
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, ["First", "Second"]);
    assert_eq!(events_this_turn(&s, EventKind::Entered), 2, "two events");
    for id in down {
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
        assert_eq!(s.characteristics(id).unwrap().name, "");
    }
}

/// "Creatures can't enter the battlefield."
fn creature_gate() -> CardDefinition {
    CardDefinition::enchantment(id("gate"), "Gate", "{0}").with_ability(Ability::Static(
        StaticAbility::cant_enter_battlefield(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
        ),
    ))
}

/// Rules 701.40f / 701.58f: a card that can't enter the battlefield as the
/// face-down creature it would be isn't manifested or cloaked: it stays in
/// the library, face up.
#[test]
fn rule_701_40f_a_card_that_cant_enter_face_down_stays_where_it_was() {
    for effect in [Effect::manifest_top(1), Effect::cloak_top(1)] {
        let (s, down) = face_down_from_library(
            effect,
            vec![CardDefinition::artifact(id("trinket"), "Trinket", "{1}")],
            |sc| sc.permanent(P0, creature_gate()),
        );
        assert!(down.is_empty());
        let card = s.player(P0).library[0];
        assert!(!s.object(card).unwrap().face_down, "still face up");
    }
}

/// Rules 701.58 / 701.58b: a cloaked creature card may be turned face up
/// for its mana cost, as a special action (it doesn't use the stack); a
/// cloaked card that isn't a creature card can't be.
#[test]
fn rule_701_58b_a_cloaked_creature_card_turns_up_for_its_mana_cost() {
    let bear = CardDefinition::creature(id("bear"), "Bear", "{1}{G}", &["Bear"], 2, 2);
    let (s, down) = face_down_from_library(Effect::cloak_top(1), vec![bear], green(2));
    let s = turn_up(&s, down[0], Payment::from_pool()).unwrap();
    assert!(s.stack.is_empty(), "a special action");
    assert!(!s.object(down[0]).unwrap().face_down);
    assert_eq!(s.characteristics(down[0]).unwrap().name, "Bear");
    let bolt = CardDefinition::instant(id("bolt-card"), "Bolt Card", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0));
    let (s, down) = face_down_from_library(Effect::cloak_top(1), vec![bolt], |sc| {
        sc.mana(P0, ManaType::Red, 1)
    });
    assert!(turn_up(&s, down[0], Payment::from_pool()).is_err());
}

/// Rules 701.58c / 701.58d: a cloaked card with morph or disguise may be
/// turned face up for its morph or disguise cost.
#[test]
fn rule_701_58c_a_cloaked_morph_or_disguise_card_turns_up_for_that_cost() {
    let (s, down) = face_down_from_library(Effect::cloak_top(1), vec![morph_beast()], green(2));
    let s = turn_up(&s, down[0], alternative(AlternativeCost::Morph)).unwrap();
    assert!(!s.object(down[0]).unwrap().face_down);
    let (s, down) = face_down_from_library(Effect::cloak_top(1), vec![disguise_elf()], green(1));
    let s = turn_up(&s, down[0], alternative(AlternativeCost::Disguise)).unwrap();
    assert!(!s.object(down[0]).unwrap().face_down);
}

/// Rules 701.58e / 701.58h / 708.2: cloaking several cards from a library cloaks them one at a
/// time, the top card first, each a 2/2 with ward {2}.
#[test]
fn rule_701_58e_several_cards_are_cloaked_one_at_a_time() {
    let (s, down) = face_down_from_library(
        Effect::cloak_top(2),
        vec![creature("First", 1, 1), creature("Second", 1, 1)],
        |sc| sc,
    );
    let names: Vec<String> = down
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, ["First", "Second"]);
    for id in down {
        assert_eq!((s.power(id), s.toughness(id)), (Some(2), Some(2)));
    }
}

/// Rule 701.58g: a cloaked instant card an effect would turn face up is
/// revealed and stays face down, and "whenever a permanent is turned face
/// up" doesn't trigger.
#[test]
fn rule_701_58g_a_cloaked_instant_stays_face_down() {
    let bolt = CardDefinition::instant(id("bolt-card"), "Bolt Card", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0));
    let unveil = instant(
        "unveil",
        vec![],
        Effect::TurnFaceUp(Objects::Matching(ObjectFilter::permanent().face_down(true))),
    );
    let watcher = trigger_artifact(
        "face-up-watcher",
        Trigger::On(EventFilter::new(EventKind::TurnedFaceUp)),
        Effect::gain_life(1),
    );
    let (s, down) = face_down_from_library(Effect::cloak_top(1), vec![bolt], |sc| {
        sc.card_in_hand(P0, unveil).permanent(P0, watcher)
    });
    let s = resolve_named(&s, P0, "unveil", vec![]);
    assert!(s.object(down[0]).unwrap().face_down);
    assert!(s.stack.is_empty(), "no trigger");
}

// ----- 701.44 explore, 701.60 suspect, 701.66 earthbend ----------------------

/// Rules 701.44 / 701.44a: a permanent that explores with an empty library
/// reveals no land card, so it gets the +1/+1 counter.
#[test]
fn rule_701_44a_exploring_with_an_empty_library_gives_the_counter() {
    let scout = creature("Scout", 1, 1).with_ability(free_ability(Effect::explore()));
    let s = Scenario::new().permanent(P0, scout).build();
    let scout = bf(&s, P0, "Scout");
    let s = resolve_top(&activate(&s, P0, scout, 0, vec![], Payment::default()).unwrap());
    assert_eq!(plus_counters(&s, scout), 1);
    assert_eq!(s.status, GameStatus::InProgress, "revealing isn't drawing");
}

/// Rules 701.60 / 701.60b / 701.60c: a suspected creature has menace and can't
/// block; suspected isn't copiable, so a token copy of it isn't suspected.
#[test]
fn rule_701_60c_a_suspected_creature_has_menace_and_cant_block() {
    let suspect = instant(
        "suspect",
        vec![TargetSpec::creature()],
        Effect::suspect(Objects::Target(0)),
    );
    let copy = instant(
        "copy",
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
            tapped: false,
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, creature("Rogue", 2, 2))
        .permanent(P1, creature("Raider", 2, 2))
        .card_in_hand(P1, suspect)
        .card_in_hand(P1, copy)
        .build();
    let rogue = bf(&s, P0, "Rogue");
    let s = resolve_named(&s, P1, "suspect", vec![Target::Object(rogue)]);
    assert!(s.has_keyword(rogue, Keyword::Menace));
    let s = resolve_named(&s, P1, "copy", vec![Target::Object(rogue)]);
    let token = *s
        .battlefield
        .iter()
        .find(|id| s.object(**id).unwrap().card.is_token)
        .unwrap();
    assert!(!s.has_keyword(token, Keyword::Menace), "not suspected");
    let raider = bf(&s, P1, "Raider");
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P1, &[raider], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let blocks = |blocker| {
        apply(
            &s,
            GameAction::declare_blockers(
                P0,
                vec![BlockDeclaration {
                    blocker,
                    attacker: raider,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(blocks(rogue).is_err(), "a suspected creature can't block");
}

/// Rules 701.66 / 701.66a: earthbend N: the target land becomes a 0/0 land
/// creature with haste and gets N +1/+1 counters; when it dies, it returns
/// to the battlefield tapped under its controller's control.
#[test]
fn rule_701_66a_earthbending_animates_a_land_that_returns_when_it_dies() {
    let bend = instant(
        "bend",
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )],
        Effect::earthbend(0, 2),
    );
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .card_in_hand(P0, bend)
        .card_in_hand(P0, murder())
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_named(&s, P0, "bend", vec![Target::Object(forest)]);
    assert!(s.is_creature(forest));
    assert!(s.has_keyword(forest, Keyword::Haste));
    assert_eq!((s.power(forest), s.toughness(forest)), (Some(2), Some(2)));
    let s = resolve_named(&s, P0, "murder", vec![Target::Object(forest)]);
    assert_eq!(s.stack.len(), 1, "the delayed trigger");
    let s = resolve_top(&s);
    let back = s.find_on_battlefield(P0, &FOREST).expect("returned");
    assert!(s.object(back).unwrap().tapped);
    assert!(!s.is_creature(back), "a new object: just a land");
}

/// Rule 701.18c: "play with the top card of your library revealed" changes
/// how its controller plays the game for as long as it applies: whatever
/// card is on top is revealed to every player, a new one after a draw.
#[test]
fn rule_701_18c_play_with_the_top_card_of_your_library_revealed() {
    let seer = CardDefinition::enchantment(id("seer"), "Seer", "{0}")
        .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed));
    let draw = instant("draw", vec![], Effect::draw(1));
    let s = Scenario::new()
        .card_in_hand(P0, draw)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let top = s.player(P0).library[0];
    assert!(!s.visible_to(top, P1), "hidden without the effect");
    let s = Scenario::new()
        .permanent(P0, seer)
        .card_in_hand(P0, instant("draw", vec![], Effect::draw(1)))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let [top, second] = [s.player(P0).library[0], s.player(P0).library[1]];
    assert!(s.visible_to(top, P1));
    assert!(!s.visible_to(second, P1), "only the top card");
    let s = resolve_named(&s, P0, "draw", vec![]);
    let top = s.player(P0).library[0];
    assert!(s.visible_to(top, P1), "the new top card");
}

/// Rules 701.46a / 611.2a: "the next time target creature adapts this
/// turn, it adapts as though it had no +1/+1 counters on it": the next
/// adapt puts its counters on although it has some; the one after that
/// does nothing again (the effect was used up).
#[test]
fn rule_701_46a_adapting_as_though_it_had_no_counters() {
    let adapter = CardDefinition::creature(
        OracleId::new("test-adapter"),
        "Adapter",
        "{1}",
        &["Mutant"],
        1,
        1,
    )
    .with_ability(Ability::activated(vec![], vec![], Effect::adapt(2)).with_text("Adapt 2."));
    let familiar = instant(
        "next-adapt",
        vec![TargetSpec::creature()],
        Effect::next_adapt_ignores_counters(Objects::Target(0)),
    );
    let s = Scenario::new()
        .permanent(P0, adapter)
        .card_in_hand(P0, familiar)
        .build();
    let a = s.find_on_battlefield_named(P0, "Adapter").unwrap();
    let adapt =
        |s: &GameState| resolve_top(&activate(s, P0, a, 0, vec![], Payment::default()).unwrap());
    let counters = |s: &GameState| s.object(a).unwrap().counter(&CounterKind::PlusOnePlusOne);
    let s = adapt(&s);
    assert_eq!(counters(&s), 2);
    let s = adapt(&s);
    assert_eq!(counters(&s), 2, "it has counters: nothing");
    let card = s.find_in_hand_named(P0, "next-adapt").unwrap();
    let s =
        resolve_top(&cast_from(&s, P0, card, vec![Target::Object(a)], Payment::default()).unwrap());
    let s = adapt(&s);
    assert_eq!(counters(&s), 4, "as though it had none");
    let s = adapt(&s);
    assert_eq!(counters(&s), 4, "used up");
}

/// Rules 608.2c / 101.4 / 701.9a: "each player discards a card. Each
/// opponent who discarded a card that shares a card type with the card you
/// discarded loses 3 life": a "this way" reference nested inside the
/// looked-back pattern (the card you discarded this resolution) is bound
/// as the condition is checked.
#[test]
fn rule_608_2c_an_opponents_discard_sharing_a_type_with_yours() {
    let yours = ObjectFilter::card_in_graveyard()
        .you_own()
        .with(Predicate::EventsThisTurn {
            event: Box::new(EventFilter::discarded(Who::You)),
            role: EventRole::Object,
            min: 1,
            max: None,
            window: Window::ThisResolution,
        });
    let matching = Condition::Happened {
        event: EventFilter::new(EventKind::Discarded)
            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer))
            .object(
                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Shares {
                    quality: SharedQuality::CardType,
                    with: Box::new(yours),
                    same_controller: false,
                    with_each: false,
                }),
            ),
        window: Window::ThisResolution,
    };
    let dread = CardDefinition::sorcery(OracleId::new("test-dread"), "Test Dread", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: Some(Amount::Fixed(1)),
            },
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::when(
                    matching,
                    Effect::LoseLife {
                        player: PlayerRef::ThatPlayer,
                        amount: Amount::Fixed(3),
                    },
                )),
            },
        ]),
    );
    let run = |theirs: OracleId| {
        let s = Scenario::new()
            .card_in_hand(P0, dread.clone())
            .hand(P0, &[GRIZZLY_BEARS])
            .hand(P1, &[theirs])
            .build();
        let card = s.find_in_hand_named(P0, "Test Dread").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
        s.player(P1).life
    };
    assert_eq!(run(SAVANNAH_LIONS), 17, "creature and creature");
    assert_eq!(run(LIGHTNING_BOLT), 20, "instant and creature");
}

/// "Each creature you control fights a different creature an opponent
/// controls."
fn melee() -> CardDefinition {
    instant(
        "melee",
        vec![],
        Effect::FightDifferentOnes {
            fighters: Objects::Matching(ObjectFilter::creature().you_control()),
            others: Objects::Matching(ObjectFilter::creature().opponent_controls()),
        },
    )
}

/// Rules 701.14a / 608.2d: "each of these fights a different one of those":
/// the controller pairs them off, and all the fights happen at once.
#[test]
fn rule_701_14a_each_fights_a_different_one() {
    let s = Scenario::new()
        .permanent(P0, creature("Ox", 2, 4))
        .permanent(P0, creature("Wolf", 3, 3))
        .permanent(P1, creature("Elk", 4, 4))
        .permanent(P1, creature("Rat", 1, 1))
        .card_in_hand(P0, melee())
        .build();
    let (ox, wolf) = (bf(&s, P0, "Ox"), bf(&s, P0, "Wolf"));
    let (elk, rat) = (bf(&s, P1, "Elk"), bf(&s, P1, "Rat"));
    let s = resolve_named(&s, P0, "melee", vec![]);
    assert_eq!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Fight {
                with: elk,
                candidates: vec![ox, wolf],
            },
        })
    );
    assert_eq!(
        mtg_engine::queries::pending_description(&s).unwrap().text,
        "Choose what fights Elk"
    );
    for wrong in [vec![], vec![rat], vec![ox, wolf]] {
        let answer = GameAction::ChooseObjects {
            player: P0,
            objects: wrong,
        };
        assert!(apply(&s, answer, &ApplyFlags::default()).is_err());
    }
    // The last one has only one left to fight: nothing to choose.
    let s = choose(&s, P0, vec![wolf]);
    assert_eq!(s.pending, None);
    assert!(s.find_in_graveyard_named(P0, "Wolf").is_some());
    assert!(s.find_in_graveyard_named(P1, "Rat").is_some());
    assert_eq!(s.object(elk).unwrap().damage, 3);
    assert_eq!(s.object(ox).unwrap().damage, 1);
    let kinds: Vec<EventKind> = s
        .history
        .this_turn
        .iter()
        .map(|e| e.kind())
        .filter(|k| matches!(k, EventKind::Fought | EventKind::DamageDealt))
        .collect();
    assert_eq!(kinds[..4], [EventKind::Fought; 4], "all before any damage");
    assert_eq!(kinds.len(), 8);
}

/// Rule 701.14a: with more of one than of the other, some fight nothing: the
/// controller chooses for each of the fewer.
#[test]
fn rule_701_14a_the_ones_left_over_dont_fight() {
    let s = Scenario::new()
        .permanent(P0, creature("Ox", 2, 4))
        .permanent(P1, creature("Elk", 4, 5))
        .permanent(P1, creature("Rat", 1, 1))
        .card_in_hand(P0, melee())
        .build();
    let (ox, elk, rat) = (bf(&s, P0, "Ox"), bf(&s, P1, "Elk"), bf(&s, P1, "Rat"));
    let s = resolve_named(&s, P0, "melee", vec![]);
    assert_eq!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::Fight {
                with: ox,
                candidates: vec![elk, rat],
            },
        })
    );
    let s = choose(&s, P0, vec![rat]);
    assert_eq!(s.object(elk).unwrap().damage, 0);
    assert_eq!(s.object(ox).unwrap().damage, 1);
    assert!(s.find_in_graveyard_named(P1, "Rat").is_some());
}

/// Rules 603.2 / 701.24a: "whenever a spell or ability causes its controller
/// to shuffle their library" sees who controls what caused the shuffle: the
/// resolving spell, or the replacement effect that shuffles a card into its
/// owner's library.
#[test]
fn a_shuffle_knows_who_controls_what_caused_it() {
    let watcher = trigger_artifact(
        "cause-watcher",
        Trigger::On(
            EventFilter::new(EventKind::Shuffled)
                .by(Who::Opponent)
                .with(EventPredicate::CauseControlledBy(Who::Opponent)),
        ),
        Effect::gain_life(1),
    );
    let shuffle = instant(
        "shuffle",
        vec![TargetSpec::player()],
        Effect::Shuffle {
            player: PlayerRef::Target(0),
        },
    );
    let wrath = instant(
        "wrath",
        vec![],
        Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, watcher)
        .permanent(P1, shuffler("Colossus"))
        .card_in_hand(P0, shuffle.clone())
        .card_in_hand(P0, wrath)
        .card_in_hand(P1, shuffle)
        .library(P0, &[FOREST])
        .library(P1, &[FOREST])
        .build();
    let causes = |s: &GameState| {
        s.history
            .this_turn
            .iter()
            .filter_map(|e| match e {
                GameEvent::Shuffled { player, cause } => Some((*player, *cause)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    // P1's own spell shuffles their library.
    let own = resolve_named(&s, P1, "shuffle", vec![Target::Player(P1)]);
    assert_eq!(causes(&own), [(P1, Some(P1))]);
    assert_eq!(own.stack.len(), 1);
    // P1's spell shuffles the other player's.
    let other = resolve_named(&s, P1, "shuffle", vec![Target::Player(P0)]);
    assert_eq!(causes(&other), [(P0, Some(P1))]);
    assert!(other.stack.is_empty());
    // P0's spell shuffles P1's library.
    let s = act(&s, GameAction::pass(P1));
    let theirs = resolve_named(&s, P0, "shuffle", vec![Target::Player(P1)]);
    assert_eq!(causes(&theirs), [(P1, Some(P0))]);
    assert!(theirs.stack.is_empty());
    // P0's spell destroys P1's creature, whose own ability shuffles it in.
    let replaced = resolve_named(&s, P0, "wrath", vec![]);
    assert_eq!(causes(&replaced), [(P1, Some(P1))]);
    assert_eq!(replaced.stack.len(), 1);
}
