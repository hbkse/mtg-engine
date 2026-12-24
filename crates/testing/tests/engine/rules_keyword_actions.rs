//! Keyword actions (rule 701): behold, investigate, explore, connive, adapt,
//! double, exchange, proliferate, empower Jace, blight (with its costs and
//! the optional additional cost, 118.8b), attach (701.3), discard up to N
//! (701.9b), reveal until (701.20a).

use crate::cards;

use crate::cards::ids::*;

use crate::common::*;

use mtg_engine::effect::{CardDestination, Condition, ExileUntil, RestDestination, RevealedChoice};

use mtg_engine::state::DelayedAt;

use mtg_engine::*;

fn cast_and_resolve_creature(s: &GameState, card: &OracleId) -> GameState {
    // The creature spell, then its enters trigger.
    resolve_top(&resolve_top(&cast(
        s,
        P0,
        card,
        vec![],
        Payment::from_pool(),
    )))
}

/// Rule 701.16a: investigate creates a Clue (111.10f), which can be
/// sacrificed for {2} to draw a card.
#[test]
fn investigate() {
    let s = Scenario::new()
        .hand(P0, &[THRABEN_INSPECTOR])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = cast_and_resolve_creature(&s, &THRABEN_INSPECTOR);
    let clue = s
        .find_on_battlefield_named(P0, "Clue Token")
        .expect("a Clue token");
    let s = resolve_top(&activate(&s, P0, clue, 0, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert!(s.find_on_battlefield_named(P0, "Clue Token").is_none());
}

/// Rule 701.16a: "investigate three times" is three investigations, each
/// a Clue and an `Investigated` event; "whenever you investigate for the
/// first time each turn" triggers on the first only, and not for an
/// opponent's investigation.
#[test]
fn rule_701_16a_investigating_n_times_and_the_first_time_each_turn() {
    let watcher = CardDefinition::creature(
        OracleId::new("test-illuminator"),
        "Test Illuminator",
        "{1}{U}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::investigates_first_time_each_turn(Who::You),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever you investigate for the first time each turn, investigate an additional time."),
    );
    let thrice = CardDefinition::sorcery(OracleId::new("test-thrice"), "Test Thrice", "{U}").spell(
        vec![],
        Effect::investigate_by(PlayerRef::Controller, Amount::Fixed(3)),
    );
    let opponents = CardDefinition::sorcery(OracleId::new("test-theirs"), "Test Theirs", "{U}")
        .spell(
            vec![TargetSpec::opponent()],
            Effect::investigate_by(PlayerRef::Target(0), Amount::Fixed(1)),
        );
    let s = Scenario::new()
        .permanent(P0, watcher.clone())
        .permanent(P1, watcher)
        .card_in_hand(P0, thrice)
        .card_in_hand(P0, opponents)
        .mana(P0, ManaType::Blue, 2)
        .build();
    let clues = |s: &GameState, p| {
        s.permanents_controlled_by(p)
            .into_iter()
            .filter(|id| s.object(*id).unwrap().card.name == "Clue Token")
            .count()
    };
    let card = s.find_in_hand_named(P0, "Test Thrice").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(clues(&s, P0), 3);
    assert_eq!(s.stack.len(), 1, "only the first investigation triggers");
    let s = resolve_top(&s);
    assert_eq!(clues(&s, P0), 4);
    assert!(
        s.stack.is_empty(),
        "the trigger's own investigation is the second"
    );

    // Target opponent investigates: their Illuminator triggers, not ours.
    let card = s.find_in_hand_named(P0, "Test Theirs").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).unwrap(),
    );
    assert_eq!(clues(&s, P1), 1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert_eq!(clues(&s, P1), 2);
}

/// Rule 701.44a: exploring reveals a land into the hand, or else puts a
/// +1/+1 counter on the explorer and lets the card go to the graveyard.
#[test]
fn explore() {
    let base = Scenario::new()
        .hand(P0, &[MERFOLK_BRANCHWALKER])
        .mana(P0, ManaType::Green, 2);
    let s = cast_and_resolve_creature(
        &base.clone().library(P0, &[FOREST]).build(),
        &MERFOLK_BRANCHWALKER,
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let walker = s.find_on_battlefield(P0, &MERFOLK_BRANCHWALKER).unwrap();
    assert_eq!(s.power(walker), Some(2));

    let s = cast_and_resolve_creature(
        &base.library(P0, &[BEAR_CUB]).build(),
        &MERFOLK_BRANCHWALKER,
    );
    let walker = s.find_on_battlefield(P0, &MERFOLK_BRANCHWALKER).unwrap();
    assert_eq!(s.power(walker), Some(3));
    let cub = s.player(P0).library[0];
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

/// Rules 701.50 / 701.50a: conniving draws, discards, and puts a +1/+1 counter on
/// the conniver only if a nonland card was discarded.
#[test]
fn connive() {
    let s = Scenario::new()
        .hand(P0, &[RAFFINES_INFORMANT, FOREST, BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast_and_resolve_creature(&s, &RAFFINES_INFORMANT);
    let informant = s.find_on_battlefield(P0, &RAFFINES_INFORMANT).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let land = choose(&s, P0, vec![forest]);
    assert_eq!(land.power(informant), Some(2), "discarded a land");
    let nonland = choose(&s, P0, vec![cub]);
    assert_eq!(nonland.power(informant), Some(3));
}

/// Rule 701.50b: a conniver that left the battlefield before its ability
/// resolved still connives as it last was: its controller draws and
/// discards (there's nothing to put the counter on).
#[test]
fn connive_after_the_conniver_left() {
    let s = Scenario::new()
        .hand(P0, &[RAFFINES_INFORMANT, LIGHTNING_BOLT, BEAR_CUB])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAFFINES_INFORMANT,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let informant = s.find_on_battlefield(P0, &RAFFINES_INFORMANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(informant)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &RAFFINES_INFORMANT).is_some());
    let s = resolve_top(&s);
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some(), "drew");
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "discarded");
}

/// Rules 701.50d / 701.50e: connive N draws N, discards N and puts a
/// counter for each nonland card discarded; connive 0 does nothing.
#[test]
fn connive_n() {
    let conniver = |n: u32| {
        CardDefinition::creature(
            OracleId::new(format!("test-conniver-{n}")),
            &format!("Test Conniver {n}"),
            "{0}",
            &[],
            1,
            1,
        )
        .with_ability(Ability::when_enters(Effect::connive_n(n)))
    };
    let s = Scenario::new()
        .card_in_hand(P0, conniver(2))
        .hand(P0, &[FOREST, BEAR_CUB, SAVANNAH_LIONS])
        .library(P0, &[SWAMP, SWAMP])
        .build();
    let card = s.find_in_hand_named(P0, "Test Conniver 2").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap(),
    ));
    assert_eq!(s.player(P0).hand.len(), 5, "drew two");
    let me = s.find_on_battlefield_named(P0, "Test Conniver 2").unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let two = choose(&s, P0, vec![cub, lions]);
    assert_eq!(two.power(me), Some(3), "two nonland cards: two counters");
    let one = choose(&s, P0, vec![forest, cub]);
    assert_eq!(one.power(me), Some(2));

    let s = Scenario::new()
        .card_in_hand(P0, conniver(0))
        .library(P0, &[SWAMP])
        .build();
    let card = s.find_in_hand_named(P0, "Test Conniver 0").unwrap();
    let s = resolve_top(&resolve_top(
        &cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap(),
    ));
    assert!(s.player(P0).hand.is_empty() && s.pending.is_none());
}

/// Rules 701.46 / 701.46a: adapt does nothing if there's already a +1/+1 counter.
#[test]
fn adapt() {
    let s = Scenario::new()
        .battlefield(P0, &[AEROMUNCULUS])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 2)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let a = s.find_on_battlefield(P0, &AEROMUNCULUS).unwrap();
    let adapt =
        |s: &GameState| resolve_top(&activate(s, P0, a, 1, vec![], Payment::from_pool()).unwrap());
    let s = adapt(&s);
    assert_eq!(
        s.object(a).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = adapt(&s);
    assert_eq!(
        s.object(a).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
}

/// Rules 701.10b-c: doubling power gives +X/+0 for its power; a negative
/// power gets lower.
#[test]
fn double_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SIEGE_WURM])
        .hand(P0, &[UNLEASH_FURY, UNLEASH_FURY])
        .mana(P0, ManaType::Red, 4)
        .build();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let fury = |s: &GameState| {
        resolve_top(&cast(
            s,
            P0,
            &UNLEASH_FURY,
            vec![Target::Object(wurm)],
            Payment::from_pool(),
        ))
    };
    let s = fury(&s);
    assert_eq!((s.power(wurm), s.toughness(wurm)), (Some(10), Some(5)));
    let s = fury(&s);
    assert_eq!(s.power(wurm), Some(20));
}

/// Rules 701.10a-b / 608.2h: "double the power and toughness of each
/// creature you control" gives each creature +X/+Y of its own power and
/// toughness as the effect begins, not the first one's; an opponent's
/// creature is untouched.
#[test]
fn double_power_and_toughness_of_each_creature() {
    let spell = CardDefinition::sorcery(OracleId::new("test-double-each"), "Double Each", "{0}")
        .spell(
            vec![],
            Effect::double_power_toughness(Objects::Matching(
                ObjectFilter::creature().you_control(),
            )),
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .battlefield(P0, &[SIEGE_WURM, SAVANNAH_LIONS, SERRA_ANGEL])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Double Each").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let pt = |id| (s.power(id), s.toughness(id));
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    assert_eq!(pt(wurm), (Some(10), Some(10)));
    assert_eq!(pt(lions), (Some(4), Some(2)));
    assert_eq!(pt(angel), (Some(8), Some(8)));
    assert_eq!(pt(bears), (Some(2), Some(2)));
}

/// Rule 701.10d: doubling a life total.
#[test]
fn double_life_total() {
    let s = Scenario::new()
        .life(P0, 13)
        .hand(P0, &[BEACON_OF_IMMORTALITY])
        .mana(P0, ManaType::White, 6)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BEACON_OF_IMMORTALITY,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 26);
    assert_eq!(
        s.player(P0).library.len(),
        1,
        "shuffled into its owner's library"
    );
}

/// "Whenever an opponent casts a spell, you may exchange control of this
/// creature and that spell. If you do, you may choose new targets for the
/// spell."
fn spell_swapper() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-spell-swapper"),
        "Spell Swapper",
        "{0}",
        &["Chimera"],
        3,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::casts(Who::Opponent, ObjectFilter::spell()),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::ExchangeControl {
                    a: Objects::This,
                    b: Objects::Triggering,
                }
                .named("exchanged"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exchanged"),
                        n: 1,
                    },
                    Effect::ChangeAnyTargetsOfTarget {
                        target: Objects::Triggering,
                    },
                ),
            ])),
        },
    ))
}

/// P1 (the active player) casts `spell` with `targets` while P0 controls
/// the Spell Swapper; its trigger resolves and P0 says yes to the exchange.
fn swap_for(spell: &OracleId, targets: Vec<Target>, mana: ManaType, n: u32) -> GameState {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, spell_swapper())
        .battlefield(P1, &[HILL_GIANT])
        .hand(P1, std::slice::from_ref(spell))
        .mana(P1, mana, n)
        .build();
    let s = cast(&s, P1, spell, targets, Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the trigger is above the spell");
    let s = resolve_top(&s);
    option(&s, P0, 1)
}

/// Rules 701.12a / 110.2: exchanging control of a permanent and a spell:
/// the spell's controller changes (it stays on the stack), it may get new
/// targets chosen by the exchanger (115.7d), and it resolves for its new
/// controller; an instant goes to its owner's graveyard.
#[test]
fn rule_701_12a_exchanging_control_of_a_spell_and_a_permanent() {
    let s = swap_for(&SHOCK, vec![Target::Player(P0)], ManaType::Red, 1);
    let swapper = s.find_on_battlefield_named(P1, "Spell Swapper");
    assert!(swapper.is_some(), "P1 controls the creature now");
    let shock = spell_at(&s, 0);
    assert_eq!(s.stack[0].controller, P0, "P0 controls the spell");
    assert_eq!(s.object(shock).unwrap().controller, P0);
    match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::NewTargets {
                must_change: false, ..
            },
            ..
        }) => {}
        other => panic!("expected P0 to choose new targets, got {other:?}"),
    }
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).life, 20);
    assert_eq!(s.object(giant).unwrap().damage, 2);
    assert!(
        s.find_in_graveyard(P1, &SHOCK).is_some(),
        "its owner's graveyard"
    );
}

/// Rules 115.7d / 608.2b: after the exchange, "target opponent" is judged
/// from the spell's new controller: the old target (the new controller) is
/// illegal, so kept it makes the spell fail to resolve; changed to the
/// other player, it's legal.
#[test]
fn rule_608_2b_targets_are_judged_from_the_spells_new_controller() {
    let ping = CardDefinition::instant(OracleId::new("test-opponent-ping"), "Opponent Ping", "{0}")
        .spell(
            vec![TargetSpec::opponent()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Target(0)),
                amount: Amount::Fixed(1),
            },
        );
    let setup = || {
        let s = Scenario::new()
            .active_player(P1)
            .permanent(P0, spell_swapper())
            .card_in_hand(P1, ping.clone())
            .build();
        let card = s.find_in_hand_named(P1, "Opponent Ping").unwrap();
        let s = cast_from(&s, P1, card, vec![Target::Player(P0)], Payment::from_pool()).unwrap();
        option(&resolve_top(&s), P0, 1)
    };
    let kept = resolve_top(&choose_targets(&setup(), P0, vec![Target::Player(P0)]));
    assert_eq!(kept.player(P0).life, 20, "its only target is illegal");
    let changed = resolve_top(&choose_targets(&setup(), P0, vec![Target::Player(P1)]));
    assert_eq!(changed.player(P1).life, 19);
    assert_eq!(changed.player(P0).life, 20);
}

/// Rules 608.3a / 110.2b: a permanent spell whose control was exchanged
/// enters under its new controller.
#[test]
fn rule_110_2b_a_permanent_spell_enters_under_its_new_controller() {
    let s = swap_for(&GRIZZLY_BEARS, vec![], ManaType::Green, 2);
    // No targets to change: nothing more to choose.
    assert!(s.pending.is_none(), "{:?}", s.pending);
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Rule 701.12a: if the creature has left the battlefield when the
/// exchange would happen, no part of it happens: the spell stays its
/// caster's.
#[test]
fn rule_701_12a_no_exchange_when_the_creature_is_gone() {
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, spell_swapper())
        .hand(P1, &[SHOCK, LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 2)
        .build();
    let swapper = s.find_on_battlefield_named(P0, "Spell Swapper").unwrap();
    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    // In response, P1 bolts the creature; P0 declines that trigger.
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Object(swapper)],
        Payment::from_pool(),
    );
    let s = option(&resolve_top(&s), P0, 0);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard_named(P0, "Spell Swapper").is_some());
    // The Shock's trigger: P0 says yes, but nothing can be exchanged.
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.stack[0].controller, P1);
}

/// Rules 701.12a-b: exchanging control; if one creature is gone, nothing
/// happens.
#[test]
fn exchange_control() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SIEGE_WURM])
        .hand(P0, &[SWITCHEROO])
        .mana(P0, ManaType::Blue, 5)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P1, &SIEGE_WURM).unwrap();
    let t = vec![Target::Object(cub), Target::Object(wurm)];
    let s2 = resolve_top(&cast(&s, P0, &SWITCHEROO, t, Payment::from_pool()));
    assert_eq!(s2.object(cub).unwrap().controller, P1);
    assert_eq!(s2.object(wurm).unwrap().controller, P0);
}

/// Rules 701.34 / 701.34a: proliferate adds one counter of each kind to each chosen
/// permanent and player.
#[test]
fn proliferate() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SIEGE_WURM])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 2)
        .counters(P0, &SIEGE_WURM, CounterKind::MinusOneMinusOne, 1)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let wurm = s.find_on_battlefield(P0, &SIEGE_WURM).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Proliferate { .. },
            ..
        })
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(
        s.object(wurm)
            .unwrap()
            .counter(&CounterKind::MinusOneMinusOne),
        1
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "then draws");
}

/// Rule 701.34a: a proliferate with nothing to choose is still a
/// proliferate: "whenever you proliferate" triggers.
#[test]
fn proliferate_with_nothing_to_choose_still_proliferates() {
    let s = Scenario::new()
        .battlefield(P0, &[SCHEMING_ASPIRANT])
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_none(), "nothing to choose");
    assert_eq!(s.stack.len(), 1, "Scheming Aspirant triggers");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

/// Rules 701.34a / 113.6k: "when you proliferate, return this card from
/// your graveyard to your hand" works from the graveyard.
#[test]
fn proliferating_triggers_a_graveyard_ability() {
    let returner = CardDefinition::creature(
        OracleId::new("test-proliferate-returner"),
        "Test Returner",
        "{U}{B}",
        &["Bat"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::proliferates(Who::You),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When you proliferate, return this card from your graveyard to your hand."),
    );
    let s = Scenario::new()
        .card_in_graveyard(P0, returner)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(
        s.player(P0)
            .graveyard
            .iter()
            .all(|id| s.object(*id).unwrap().card.name != "Test Returner")
    );
    assert!(
        s.player(P0)
            .hand
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Test Returner")
    );
}

/// Rules 614.1a / 701.34a: "if you would proliferate, proliferate twice
/// instead" is two whole proliferates: two choices, two counters, two
/// "whenever you proliferate" triggers.
#[test]
fn proliferate_twice_instead() {
    let s = Scenario::new()
        .battlefield(P0, &[TEKUTHAL_INQUIRY_DOMINUS, SCHEMING_ASPIRANT, BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[STEADY_PROGRESS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &STEADY_PROGRESS,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    assert!(
        matches!(
            s.pending,
            Some(Decision::EffectChoice {
                choice: EffectChoice::Proliferate { .. },
                ..
            })
        ),
        "a second proliferate"
    );
    let s = choose_targets(&s, P0, vec![Target::Object(cub)]);
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        3
    );
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "then draws");
    assert_eq!(s.stack.len(), 2, "two proliferates, two triggers");
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 16);
}

/// Rule 700.5: devotion counts colored mana symbols among the mana costs
/// of permanents you control (hybrid symbols count).
#[test]
fn devotion_gray_merchant() {
    let s = Scenario::new()
        .battlefield(P0, &[SEVERED_LEGION, KITCHEN_FINKS])
        .hand(P0, &[GRAY_MERCHANT_OF_ASPHODEL])
        .mana(P0, ManaType::Black, 5)
        .build();
    let s = cast_and_resolve_creature(&s, &GRAY_MERCHANT_OF_ASPHODEL);
    // {B}{B} (Merchant) + {B}{B} (Legion); Finks's {G/W} isn't black.
    assert_eq!(s.player(P1).life, 16);
    assert_eq!(s.player(P0).life, 24);
}

/// Rule 701.22d: "whenever you scry" triggers once the scry is done (here
/// before Opt's draw).
#[test]
fn whenever_you_scry_flamespeaker_adept() {
    let s = Scenario::new()
        .battlefield(P0, &[FLAMESPEAKER_ADEPT])
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let adept = s.find_on_battlefield(P0, &FLAMESPEAKER_ADEPT).unwrap();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert_eq!(s.stack.len(), 1, "the trigger");
    let s = resolve_top(&s);
    assert_eq!(s.power(adept), Some(4));
    assert!(s.has_keyword(adept, Keyword::FirstStrike));
}

/// "Whenever you choose to put one or more cards on the bottom of your
/// library while scrying, exile that many cards from the bottom of your
/// library."
fn scry_bottom_watcher() -> CardDefinition {
    CardDefinition::enchantment(
        OracleId::new("test-scry-bottom-watcher"),
        "Test Scry Bottom Watcher",
        "{0}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::scried_to_bottom(Who::You)),
            vec![],
            Effect::Exile {
                what: Objects::BottomOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::EventAmount),
                },
                until_source_leaves: false,
            },
        )
        .with_text("Whenever you choose to put one or more cards on the bottom of your library while scrying, exile that many cards from the bottom of your library."),
    )
}

/// Rules 701.22a / 701.22d: an event of its own records how many cards
/// went to the bottom ("that many"), and "one or more on the bottom" doesn't
/// trigger when every card stays on top; 401.1: the bottom cards of the
/// library are exiled, the bottommost first.
#[test]
fn scry_to_the_bottom_counts_the_cards() {
    let s = Scenario::new()
        .permanent(P0, scry_bottom_watcher())
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, SWAMP, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.stack.len(), 1, "the trigger");
    assert!(s.find_in_hand(P0, &SWAMP).is_some(), "Opt drew");
    let s = resolve_top(&s);
    assert!(
        s.exile
            .iter()
            .any(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
    );
    assert_eq!(s.exile.len(), 1, "that many: one");
    assert_eq!(s.player(P0).library.len(), 2);
    // Kept on top: no trigger.
    let s = Scenario::new()
        .permanent(P0, scry_bottom_watcher())
        .hand(P0, &[OPT])
        .library(P0, &[FOREST, SWAMP])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &OPT, vec![], Payment::from_pool()));
    let s = choose(&s, P0, vec![]);
    assert!(s.stack.is_empty());
    assert!(s.exile.is_empty());
}

/// Rules 701.25d / 701.25c: "whenever you surveil" triggers after the
/// surveil, even with nothing to look at; surveil 0 would be no event.
#[test]
fn whenever_you_surveil_dimir_spybug() {
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_SPYBUG, RUNE_SEALED_WALL])
        .library(P0, &[FOREST])
        .build();
    let spybug = s.find_on_battlefield(P0, &DIMIR_SPYBUG).unwrap();
    let wall = s.find_on_battlefield(P0, &RUNE_SEALED_WALL).unwrap();
    let s = resolve_top(&activate(&s, P0, wall, 1, vec![], Payment::from_pool()).unwrap());
    let forest = s.player(P0).library[0];
    let s = resolve_top(&choose(&s, P0, vec![forest]));
    assert_eq!(s.power(spybug), Some(2));
    // An empty library: the surveil is impossible but still happens.
    let s = Scenario::new()
        .battlefield(P0, &[DIMIR_SPYBUG, RUNE_SEALED_WALL])
        .build();
    let spybug = s.find_on_battlefield(P0, &DIMIR_SPYBUG).unwrap();
    let wall = s.find_on_battlefield(P0, &RUNE_SEALED_WALL).unwrap();
    let s = resolve_top(&activate(&s, P0, wall, 1, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.stack.len(), 1, "triggered");
    let s = resolve_top(&s);
    assert_eq!(s.power(spybug), Some(2));
}

/// Rule 701.12g: exchanging a life total with a toughness: the player's
/// life becomes the old toughness, and the toughness is set (layer 7b) to
/// the old life total, so a +1/+1 counter still counts on top.
#[test]
fn tree_of_redemption_exchanges_life_and_toughness() {
    let s = Scenario::new()
        .life(P0, 5)
        .battlefield(P0, &[TREE_OF_REDEMPTION])
        .counters(P0, &TREE_OF_REDEMPTION, CounterKind::PlusOnePlusOne, 1)
        .build();
    let tree = s.find_on_battlefield(P0, &TREE_OF_REDEMPTION).unwrap();
    let index = s
        .abilities_of(tree)
        .iter()
        .position(|a| matches!(a, Ability::Activated(_)))
        .unwrap();
    let s = resolve_top(&activate(&s, P0, tree, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).life, 14);
    assert_eq!(s.toughness(tree), Some(6), "base 5, +1/+1 counter");
    assert_eq!(s.power(tree), Some(1));
}

/// Rule 701.17b: "you may mill two cards" can't be chosen with one card in
/// the library (Daggerfang Duo): nothing is asked and nothing is milled;
/// with two it is offered.
#[test]
fn a_player_cant_choose_to_mill_more_cards_than_their_library_holds() {
    let enter = |library: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[DAGGERFANG_DUO])
            .library(P0, library)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        resolve_top(&resolve_top(&cast(
            &s,
            P0,
            &DAGGERFANG_DUO,
            vec![],
            Payment::from_pool(),
        )))
    };
    let one = enter(&[FOREST]);
    assert!(one.pending.is_none(), "no choice offered");
    assert_eq!(one.player(P0).library.len(), 1);
    let two = enter(&[FOREST, FOREST]);
    assert!(matches!(two.pending, Some(Decision::EffectChoice { .. })));
}

/// Rules 701.17c / 614.1a: "mill three cards, then put a creature card from
/// among the cards milled this way into your hand" with Rest in Peace out:
/// the milled cards were exiled instead, and are found there.
#[test]
fn cards_milled_this_way_are_found_where_a_replacement_put_them() {
    let dig = CardDefinition::sorcery(OracleId::new("test-dig"), "Test Dig", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }
            .named("milled"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: mtg_engine::effect::CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[REST_IN_PEACE])
        .card_in_hand(P0, dig)
        .library(P0, &[GRIZZLY_BEARS, FOREST, HILL_GIANT, ISLAND])
        .exile(P0, &[BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "Test Dig").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert!(s.player(P0).graveyard.is_empty(), "exiled instead");
    assert!(s.pending.is_some(), "the creature cards milled are offered");
    let cub = exiled(&s, &BEAR_CUB);
    let forest = exiled(&s, &FOREST);
    for not_offered in [cub, forest] {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![not_offered]
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "not milled this way, or not a creature"
        );
    }
    let giant = exiled(&s, &HILL_GIANT);
    let s = choose(&s, P0, vec![giant]);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Rule 701.17d: Infernal Genesis mills one card and asks for its mana
/// value; with Bruvac doubling the mill, both cards count (the sum).
#[test]
fn infernal_genesis_sums_the_milled_cards_when_a_mill_is_doubled() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::Untap)
        .battlefield(P0, &[INFERNAL_GENESIS, BRUVAC_THE_GRANDILOQUENT])
        .library(P1, &[BEAR_CUB, LIGHTNING_BOLT, FOREST])
        .build();
    let s = advance_until(&s, |s| s.turn.step == Step::Upkeep && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P1, &LIGHTNING_BOLT).is_some());
    let minions = s
        .permanents()
        .filter(|o| o.controller == P1 && o.card.name == "Minion Token")
        .count();
    assert_eq!(minions, 3, "mana values 2 + 1");
}

/// Rules 614.1a / 701.17a: "if an opponent would mill one or more cards,
/// they mill that many cards plus four instead": milling one mills five;
/// with a doubler too, the order matters (plus four, doubled: ten; doubled,
/// plus four: six) and the older effect applies first. Our own mill isn't
/// an opponent's.
#[test]
fn a_mill_can_be_that_many_plus_n() {
    let plus_four = CardDefinition::enchantment(OracleId::new("plus-four"), "Plus Four", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Mill { who: Who::Opponent },
            instead: Instead::Plus(Amount::Fixed(4)),
        }));
    let mill = |who: PlayerRef| {
        CardDefinition::sorcery(OracleId::new("mill-one"), "Mill One", "{0}").spell(
            vec![],
            Effect::Mill {
                player: who,
                count: Amount::Fixed(1),
            },
        )
    };
    let run = |extra: Option<OracleId>, who: PlayerRef| {
        let sc = Scenario::new()
            .permanent(P0, plus_four.clone())
            .card_in_hand(P0, mill(who))
            .unknown_library(P0, 20)
            .unknown_library(P1, 20);
        let sc = match extra {
            Some(card) => sc.battlefield(P0, &[card]),
            None => sc,
        };
        let s = sc.build();
        resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("mill-one"),
            vec![],
            Payment::from_pool(),
        ))
    };
    let s = run(None, PlayerRef::EachOpponent);
    assert_eq!(s.player(P1).graveyard.len(), 5);
    let s = run(None, PlayerRef::Controller);
    assert_eq!(
        s.player(P0).graveyard.len(),
        2,
        "our own: one, and the spell"
    );
    let s = run(Some(BRUVAC_THE_GRANDILOQUENT), PlayerRef::EachOpponent);
    assert_eq!(s.player(P1).graveyard.len(), 10, "plus four, then doubled");
    assert_eq!(s.replacement_choices.len(), 1, "the order matters");
}

/// Rule 701.9c: with Library of Leng, Spellbound Dragon's discarded card may
/// go on top of the library instead, unrevealed: its mana value is then
/// undefined, so the Dragon gets +0/+0. Discarded normally, +6/+0.
#[test]
fn a_card_discarded_into_a_hidden_zone_has_no_characteristics() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SPELLBOUND_DRAGON, LIBRARY_OF_LENG])
        .hand(P0, &[SHIVAN_DRAGON])
        .library(P0, &[FOREST])
        .build();
    let dragon = s.find_on_battlefield(P0, &SPELLBOUND_DRAGON).unwrap();
    let shivan = s.find_in_hand(P0, &SHIVAN_DRAGON).unwrap();
    let s = resolve_top(&attack(&s, P0, &[dragon], P1));
    let s = choose(&s, P0, vec![shivan]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::DiscardToLibrary { .. },
            ..
        })
    ));
    let hidden = choose(&s, P0, vec![shivan]);
    assert_eq!(hidden.power(dragon), Some(3));
    let top = hidden.player(P0).library[0];
    assert_eq!(hidden.object(top).unwrap().card.name, "Shivan Dragon");
    let seen = choose(&s, P0, vec![]);
    assert_eq!(seen.power(dragon), Some(3 + 6));
    assert!(seen.find_in_graveyard(P0, &SHIVAN_DRAGON).is_some());
}

/// P0 casts a sorcery targeting P1 that does `effect`; P1 controls Library
/// of Leng and holds `hand`. The state once it has resolved as far as it
/// can.
fn discard_with_leng(effect: Effect, hand: &[OracleId]) -> GameState {
    let spell = CardDefinition::sorcery(OracleId::new("test-discard"), "Test Discard", "{0}")
        .spell(vec![TargetSpec::player()], effect);
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .battlefield(P1, &[LIBRARY_OF_LENG])
        .hand(P1, hand)
        .library(P1, &[FOREST])
        .build();
    let spell = s.find_in_hand_named(P0, "Test Discard").unwrap();
    resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, spell)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    )
}

/// "If a spell or ability an opponent controls causes you to discard a
/// card, you may reveal that card and put it on top of your library
/// instead of putting it anywhere else."
fn test_academy() -> CardDefinition {
    CardDefinition::land(OracleId::new("test-academy"), "Test Academy").with_ability(
        Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Discarded {
                what: ObjectFilter::in_zone(FilterZone::Any),
                by_opponent: true,
            },
            instead: Instead::MayPutOnTopOfLibrary { reveal: true },
        }),
    )
}

/// Rules 614.1a / 701.9a / 701.20a: "you may reveal that card and put it on
/// top of your library instead", for a discard an opponent's spell causes:
/// the card chosen is revealed (logged, and every player knows it on top
/// of the library), the rest discarded; a discard of your own spell's
/// doesn't offer it.
#[test]
fn a_discard_an_opponent_causes_may_be_revealed_and_put_on_top() {
    let discard = || {
        CardDefinition::sorcery(OracleId::new("test-discard"), "Test Discard", "{0}").spell(
            vec![TargetSpec::player()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            },
        )
    };
    let cast_at = |caster: PlayerId| {
        let s = Scenario::new()
            .active_player(caster)
            .card_in_hand(caster, discard())
            .permanent(P1, test_academy())
            .hand(P1, &[SHIVAN_DRAGON, BEAR_CUB])
            .library(P1, &[FOREST])
            .build();
        let spell = s.find_in_hand_named(caster, "Test Discard").unwrap();
        resolve_top(
            &apply(
                &s,
                GameAction::cast(caster, spell)
                    .targets(vec![Target::Player(P1)])
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE,
            )
            .unwrap(),
        )
    };
    let s = cast_at(P0);
    assert!(asks_discard_to_library(&s));
    let shivan = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P1, vec![shivan]);
    assert!(s.player(P1).hand.is_empty());
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Shivan Dragon");
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        s.object(top).unwrap().known_to.contains(&P0),
        "the opponent saw it revealed"
    );
    let log = queries::log_text(&s.view_for(P0));
    assert!(
        log.contains(&"Player 2 reveals Shivan Dragon".to_string()),
        "701.20a: {log:?}"
    );
    // The log holds what the choice's `apply` did.
    let revealed = s.log.iter().any(|e| {
        let text = format!("{e:?}");
        text.contains("log-reveals") && text.contains("Shivan Dragon")
    });
    assert!(revealed, "the reveal is logged");

    // Their own spell's discard: no choice, both are discarded.
    let s = cast_at(P1);
    let s = if s.pending.is_some() {
        let ids = s.player(P1).hand.clone();
        choose(&s, P1, ids)
    } else {
        s
    };
    assert!(!asks_discard_to_library(&s));
    assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

fn asks_discard_to_library(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P1,
            choice: EffectChoice::DiscardToLibrary { .. },
            ..
        })
    )
}

/// Rules 701.9a / 614.1a: Library of Leng applies to every discard an effect
/// causes, not only a card its player chooses (its rulings): "discard two
/// cards" with only two in hand discards them both, and they may go on top
/// of the library.
#[test]
fn a_whole_hand_discarded_by_an_effect_may_go_on_top_of_the_library() {
    let s = discard_with_leng(
        Effect::Discard {
            player: PlayerRef::Target(0),
            count: Some(Amount::Fixed(2)),
        },
        &[SHIVAN_DRAGON, BEAR_CUB],
    );
    assert!(asks_discard_to_library(&s));
    let shivan = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P1, vec![shivan]);
    assert!(s.player(P1).hand.is_empty());
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Shivan Dragon");
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
}

/// Rules 701.9b / 614.1a: a card discarded at random may go on top too
/// (Library of Leng's ruling: its player sees it before deciding).
#[test]
fn a_card_discarded_at_random_may_go_on_top_of_the_library() {
    let s = discard_with_leng(
        Effect::DiscardAtRandom {
            player: PlayerRef::Target(0),
            count: Amount::Fixed(1),
        },
        &[SHIVAN_DRAGON],
    );
    assert!(asks_discard_to_library(&s));
    let shivan = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P1, vec![shivan]);
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Shivan Dragon");
}

/// Rules 701.9a / 614.1a: a card another player chooses from the hand and
/// the hand's owner discards ("you choose a card from it; that player
/// discards that card") may go on top too.
#[test]
fn a_card_an_opponent_chooses_to_discard_may_go_on_top_of_the_library() {
    let s = discard_with_leng(
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: mtg_engine::effect::CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand(),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
        },
        &[SHIVAN_DRAGON, BEAR_CUB],
    );
    let shivan = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![shivan]);
    assert!(asks_discard_to_library(&s));
    let s = choose(&s, P1, vec![shivan]);
    let top = s.player(P1).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Shivan Dragon");
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Rules 701.9a / 614.1a: "that player discards [the chosen card]" as its
/// own instruction may put it on top too; declined, it's discarded.
#[test]
fn a_chosen_card_discarded_by_a_later_instruction_may_go_on_top_of_the_library() {
    let s = discard_with_leng(
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: mtg_engine::effect::CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::DiscardObjects(Objects::named("taken")),
        ]),
        &[SHIVAN_DRAGON, BEAR_CUB],
    );
    let shivan = s.find_in_hand(P1, &SHIVAN_DRAGON).unwrap();
    let s = choose(&s, P0, vec![shivan]);
    assert!(asks_discard_to_library(&s));
    let s = choose(&s, P1, vec![]);
    assert!(s.find_in_graveyard(P1, &SHIVAN_DRAGON).is_some());
}

/// Rule 701.9a: a card an opponent's spell chooses from your hand and puts
/// into your graveyard ("you choose a card from it; that player discards
/// that card") is discarded, caused by that opponent's spell — Obstinate
/// Baloth's "if a spell or ability an opponent controls causes you to
/// discard" replacement applies (614.1a).
#[test]
fn a_card_chosen_from_a_hand_and_discarded_is_discarded_by_that_spell() {
    let s = Scenario::new()
        .hand(P0, &[COERCION])
        .hand(P1, &[OBSTINATE_BALOTH, FOREST])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &COERCION,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let baloth = s.find_in_hand(P1, &OBSTINATE_BALOTH).unwrap();
    let s = choose(&s, P0, vec![baloth]);
    assert!(s.find_on_battlefield(P1, &OBSTINATE_BALOTH).is_some());
    assert!(s.find_in_graveyard(P1, &OBSTINATE_BALOTH).is_none());
}

/// Rule 701.9b: "discard up to two cards, then draw that many cards": the
/// player chooses none, one or two.
#[test]
fn discard_up_to_n_cards() {
    let spell = CardDefinition::sorcery(OracleId::new("test-up-to-two"), "up to two", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: Some(Amount::Fixed(2)),
            }
            .named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .hand(P0, &[FOREST, FOREST, FOREST])
        .library(P0, &[BEAR_CUB, BEAR_CUB, BEAR_CUB])
        .build();
    let card = s.find_in_hand_named(P0, "up to two").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    let forests: Vec<ObjectId> = s.player(P0).hand.clone();
    let three = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: forests.clone(),
        },
        &ApplyFlags::NONE,
    );
    assert!(three.is_err(), "at most two");
    let s = choose(&s, P0, forests[..2].to_vec());
    assert_eq!(s.player(P0).graveyard.len(), 3, "two Forests and the spell");
    assert_eq!(s.player(P0).hand.len(), 3, "a Forest and two Bears");
    assert_eq!(s.player(P0).library.len(), 1);
}

fn cast_test_spell(s: &GameState, spell: CardDefinition) -> GameState {
    let name = spell.name.clone();
    let s = Scenario::new().card_in_hand(P0, spell).add_to(s);
    let card = s.find_in_hand_named(P0, &name).unwrap();
    resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    )
}

/// Rules 701.20a / 608.2c: "reveal cards until you reveal a creature card.
/// Put that card onto the battlefield ... put a +1/+1 counter on it": the
/// found card is the one the next instruction is about, where it went.
#[test]
fn reveal_until_a_match_and_that_card() {
    let spell = CardDefinition::sorcery(OracleId::new("test-reveal"), "reveal", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            }
            .named("revealed"),
            Effect::PutCounters {
                on: Objects::named("revealed"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    );
    let s = Scenario::new()
        .library(P0, &[FOREST, FOREST, BEAR_CUB, SAVANNAH_LIONS])
        .build();
    let s = cast_test_spell(&s, spell);
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(s.power(bear), Some(3));
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library, ["Savannah Lions", "Forest", "Forest"]);
}

/// Rules 701.20a / 608.2h: "reveal cards until you reveal a creature card
/// with lesser mana value [than target creature]": the bound is computed
/// from the resolution (its target) before the cards are judged.
#[test]
fn reveal_until_a_computed_mana_value() {
    let spell = CardDefinition::sorcery(OracleId::new("test-reveal-lesser"), "reveal", "{0}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::ManaValue,
                        }),
                        -1,
                    )),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: None,
                choose: None,
            },
        );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell)
        .library(P0, &[SERRA_ANGEL, BEAR_CUB, SAVANNAH_LIONS, FOREST])
        .build();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let card = s.find_in_hand_named(P0, "reveal").unwrap();
    let s = resolve_top(
        &apply(
            &s,
            GameAction::cast(P0, card)
                .targets(vec![Target::Object(cub)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(
        s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some(),
        "mana value 1, less than the Cub's 2"
    );
    let library: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library.first().map(String::as_str), Some("Forest"));
    assert_eq!(library.len(), 3);
}

/// Rules 701.20a / 608.2d: "reveal cards until you reveal two creature
/// cards. Put any number of those creature cards onto the battlefield,
/// then put the rest of the revealed cards on the bottom".
#[test]
fn reveal_until_n_matches_then_choose_among_them() {
    let creature_card = || ObjectFilter::card_in_library().with_type(CardType::Creature);
    let spell = CardDefinition::sorcery(OracleId::new("test-reveal-two"), "reveal two", "{0}")
        .spell(
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: creature_card(),
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: Some(Amount::Fixed(2)),
                choose: Some(RevealedChoice {
                    filter: creature_card(),
                    together: vec![],
                }),
            },
        );
    let s = Scenario::new()
        .library(P0, &[FOREST, BEAR_CUB, FOREST, SAVANNAH_LIONS, SERRA_ANGEL])
        .build();
    let s = cast_test_spell(&s, spell);
    let bear = s.player(P0).library[1];
    let lions = s.player(P0).library[3];
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) => assert_eq!(
            candidates,
            &vec![bear, lions],
            "not the Angel: not revealed"
        ),
        other => panic!("expected a choice, got {other:?}"),
    }
    let s = choose(&s, P0, vec![lions]);
    assert!(s.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.name, "Serra Angel");
    assert_eq!(s.player(P0).library.len(), 4);
}

/// Rule 701.22c: Eager Construct has each player scry; they decide in APNAP
/// order, each about their own library.
#[test]
fn each_player_scries_in_apnap_order() {
    let s = Scenario::new()
        .hand(P0, &[EAGER_CONSTRUCT])
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, SWAMP])
        .library(P1, &[ISLAND, MOUNTAIN])
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &EAGER_CONSTRUCT,
        vec![],
        Payment::from_pool(),
    )));
    let decider = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice { player, .. }) => *player,
        other => panic!("expected a choice, got {other:?}"),
    };
    assert_eq!(decider(&s), P0);
    let s = option(&s, P0, 1);
    let forest = s.player(P0).library[0];
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(decider(&s), P1);
    let s = option(&s, P1, 1);
    let island = s.player(P1).library[0];
    let s = choose(&s, P1, vec![island]);
    assert_eq!(
        s.object(s.player(P0).library[1]).unwrap().card.name,
        "Forest"
    );
    assert_eq!(
        s.object(s.player(P1).library[1]).unwrap().card.name,
        "Island"
    );
}

/// The Jace planeswalker tokens `p` controls.
fn jace_tokens(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.controller == p && o.card.is_token && o.card.name == "Jace Token")
        .map(|o| o.id)
        .collect()
}

/// Rules 701.4 / 701.4a: "behold a Jace" means reveal a Jace card from your hand or
/// choose a Jace permanent you control. Countersculpt's additional cost is
/// "behold a Jace or pay {1}": a card or permanent without that quality, or
/// someone else's Jace, doesn't do, and a revealed card stays in hand.
#[test]
fn behold_reveals_a_matching_card_or_chooses_a_matching_permanent() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .hand(P1, &[COUNTERSCULPT, FOREST])
        .card_in_hand(P1, test_jace())
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let wrong = Payment {
        additional: vec![AdditionalCost::Behold(forest)],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P1, &COUNTERSCULPT, vec![Target::Object(bear)], wrong).is_err());
    assert!(
        try_cast(
            &s,
            P1,
            &COUNTERSCULPT,
            vec![Target::Object(bear)],
            Payment::from_pool()
        )
        .is_err(),
        "without beholding, {{1}} more is needed"
    );
    let jace = s.find_in_hand_named(P1, "Test Jace").unwrap();
    let behold = Payment {
        additional: vec![AdditionalCost::Behold(jace)],
        ..Payment::from_pool()
    };
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSCULPT,
        vec![Target::Object(bear)],
        behold,
    ));
    assert!(
        s.player(P1).hand.contains(&jace),
        "a revealed card stays in hand"
    );
    assert_eq!(jace_tokens(&s, P1).len(), 1);

    // A Jace permanent: only one its beholder controls.
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .permanent(P0, test_jace())
        .hand(P1, &[COUNTERSCULPT])
        .battlefield(P1, &[FOREST])
        .permanent(P1, test_jace())
        .mana(P1, ManaType::Blue, 2)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear = spell_at(&s, 0);
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let behold = |object| Payment {
        additional: vec![AdditionalCost::Behold(object)],
        ..Payment::from_pool()
    };
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let theirs = s.find_on_battlefield_named(P0, "Test Jace").unwrap();
    let mine = s.find_on_battlefield_named(P1, "Test Jace").unwrap();
    for wrong in [forest, theirs] {
        assert!(
            try_cast(
                &s,
                P1,
                &COUNTERSCULPT,
                vec![Target::Object(bear)],
                behold(wrong)
            )
            .is_err()
        );
    }
    let s = resolve_top(&cast(
        &s,
        P1,
        &COUNTERSCULPT,
        vec![Target::Object(bear)],
        behold(mine),
    ));
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some(), "countered");
    assert!(
        s.object(mine).is_some_and(|o| !o.tapped),
        "a chosen permanent stays as it was"
    );
}

/// Rules 701.71 / 701.71a: to empower Jace N, create a Jace planeswalker token with 0
/// loyalty if you control none, then put N loyalty counters on a Jace token
/// you control. Protege's Awakening empowers Jace 6: the first time creates
/// the token with 6 loyalty, the second puts 6 more on that same token.
#[test]
fn empower_jace_creates_a_jace_token_once_then_adds_loyalty_to_it() {
    let s = Scenario::new()
        .hand(P0, &[PROTEGES_AWAKENING, PROTEGES_AWAKENING])
        .library(P0, &[ISLAND, ISLAND])
        .mana(P0, ManaType::Blue, 8)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PROTEGES_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    let jaces = jace_tokens(&s, P0);
    assert_eq!(jaces.len(), 1);
    let jace = jaces[0];
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 6);
    let chars = s.characteristics(jace).unwrap();
    assert!(chars.has_type(CardType::Planeswalker));
    assert_eq!(chars.colors, vec![Color::Blue]);

    let s = resolve_top(&cast(
        &s,
        P0,
        &PROTEGES_AWAKENING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(jace_tokens(&s, P0), vec![jace], "still one token");
    assert_eq!(s.object(jace).unwrap().counter(&CounterKind::Loyalty), 12);
}

fn minus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counter(&CounterKind::MinusOneMinusOne)
}

/// Rules 701.68 / 701.68a / 701.68c: "blight 2, then the blighted creature gains
/// flying": the player chooses one of their creatures as it resolves; it
/// gets two -1/-1 counters and is "the blighted creature".
#[test]
fn blight_puts_counters_on_a_chosen_creature() {
    let spell = CardDefinition::sorcery(OracleId::new("test-blight-2"), "Test Blight Two", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::blight(2),
                Effect::gain_keyword(Objects::named("blighted"), Keyword::Flying),
            ]),
        );
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Blight Two").unwrap();
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        &s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Blight {
                counters: 2,
                optional: false,
                ..
            },
            ..
        })
    ));
    let s = choose(&s, P0, vec![cub]);
    // The Cub dies to the state-based action (0 toughness), as it was blighted.
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    assert_eq!(minus_counters(&s, angel), 0);
}

/// Rule 701.68b: "you may blight 1. If you do, draw a card": declining, or
/// having no creature, skips the "if you do"; "each opponent blights 1"
/// has each opponent choose.
#[test]
fn may_blight_and_opponents_blight() {
    let spell = CardDefinition::sorcery(OracleId::new("test-may-blight"), "Test May Blight", "{0}")
        .spell(vec![], Effect::may_blight(1, Effect::draw(1)));
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, spell.clone())
        .library(P0, &[FOREST; 3])
        .build();
    let card = s.find_in_hand_named(P0, "Test May Blight").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let asked = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let hand = asked.player(P0).hand.len();
    let yes = choose(&asked, P0, vec![angel]);
    assert_eq!(minus_counters(&yes, angel), 1);
    assert_eq!(yes.player(P0).hand.len(), hand + 1);
    let no = choose(&asked, P0, vec![]);
    assert_eq!(minus_counters(&no, angel), 0);
    assert_eq!(no.player(P0).hand.len(), hand);
    // No creature: nothing to decide, no card drawn.
    let empty = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[FOREST; 3])
        .build();
    let card = empty.find_in_hand_named(P0, "Test May Blight").unwrap();
    let e = resolve_top(&cast_from(&empty, P0, card, vec![], Payment::default()).unwrap());
    assert!(e.pending.is_none());
    assert_eq!(e.player(P0).hand.len(), 0);

    let opponents =
        CardDefinition::sorcery(OracleId::new("test-opp-blight"), "Test Opp Blight", "{0}").spell(
            vec![],
            Effect::Blight {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
                optional: false,
                then: None,
                otherwise: None,
            },
        );
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .card_in_hand(P0, opponents)
        .build();
    let card = s.find_in_hand_named(P0, "Test Opp Blight").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let theirs = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    assert_eq!(minus_counters(&s, theirs), 1, "their only creature");
}

/// Rule 701.68a as costs: "{T}, Blight 1: ..." names the creature in the
/// payment; "blight 2 or pay {1}" pays with a creature or with the mana;
/// "blight X" (X no greater than the greatest toughness among creatures
/// you control) puts X counters.
#[test]
fn blight_costs() {
    let pinger = CardDefinition::creature(
        OracleId::new("test-blight-pinger"),
        "Test Blight Pinger",
        "{0}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::blight(1)], vec![], Effect::draw(1))
            .with_text("{T}, Blight 1: Draw a card."),
    );
    let or_pay = CardDefinition::instant(
        OracleId::new("test-blight-or-pay"),
        "Test Blight Or Pay",
        "{0}",
    )
    .with_ability(Ability::AdditionalCost(Cost::BlightOrPay {
        count: 2,
        mana: ManaCost::parse("{1}").unwrap(),
    }))
    .spell(vec![], Effect::gain_life(1));
    let blight_x = CardDefinition::sorcery(OracleId::new("test-blight-x"), "Test Blight X", "{0}")
        .with_ability(Ability::AdditionalCost(Cost::BlightX {
            max: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::creature().you_control()),
                what: Aggregate::GreatestToughness,
            },
        }))
        .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, FOREST])
        .permanent(P0, pinger)
        .card_in_hand(P0, or_pay)
        .card_in_hand(P0, blight_x)
        .library(P0, &[FOREST; 3])
        .build();
    let pinger = s
        .find_on_battlefield_named(P0, "Test Blight Pinger")
        .unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let blighting = |id| Payment {
        additional: vec![AdditionalCost::Blight(id)],
        ..Payment::default()
    };
    assert!(
        activate(&s, P0, pinger, 0, vec![], Payment::default()).is_err(),
        "nothing blighted"
    );
    let a = activate(&s, P0, pinger, 0, vec![], blighting(angel)).unwrap();
    assert_eq!(minus_counters(&a, angel), 1);

    let card = s.find_in_hand_named(P0, "Test Blight Or Pay").unwrap();
    let b = cast_from(&s, P0, card, vec![], blighting(angel)).unwrap();
    assert_eq!(minus_counters(&b, angel), 2);
    assert!(
        cast_from(&s, P0, card, vec![], Payment::default()).is_err(),
        "{{1}} unpaid"
    );
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let m = cast_from(&s, P0, card, vec![], Payment::tap(&[forest])).unwrap();
    assert_eq!(minus_counters(&m, angel), 0);

    let card = s.find_in_hand_named(P0, "Test Blight X").unwrap();
    let with_x = |x| {
        GameAction::cast(P0, card)
            .x(x)
            .payment(blighting(angel))
            .build()
    };
    let x = apply(&s, with_x(3), &ApplyFlags::NONE).unwrap();
    assert_eq!(minus_counters(&x, angel), 3);
    assert!(
        apply(&s, with_x(5), &ApplyFlags::NONE).is_err(),
        "greater than the greatest toughness (4)"
    );
}

/// Rules 701.68b / 113.6i: a player can't blight a creature that can't have
/// -1/-1 counters put on it: it's among neither the choices of a resolving
/// blight nor a cost's candidates, and with no other creature the player
/// can't choose to blight.
#[test]
fn blight_skips_creatures_that_cant_have_minus_counters() {
    let named =
        |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &["Goblin"], 2, 2);
    let sturdy = |name: &str, counter: CounterKind| {
        named(name).with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::attached_self(),
            Some(counter),
        )))
    };
    let spell = CardDefinition::sorcery(OracleId::new("test-blight"), "Test Blight", "{0}").spell(
        vec![],
        Effect::Blight {
            player: PlayerRef::Controller,
            count: Amount::Fixed(1),
            optional: true,
            then: Some(Box::new(Effect::gain_life(1))),
            otherwise: Some(Box::new(Effect::gain_life(5))),
        },
    );
    let pinger =
        CardDefinition::artifact(OracleId::new("test-pinger"), "Pinger", "{0}").with_ability(
            Ability::activated(vec![Cost::blight(1)], vec![], Effect::gain_life(1)),
        );
    let position = Scenario::new()
        .permanent(P0, sturdy("Sturdy", CounterKind::MinusOneMinusOne))
        .permanent(P0, pinger)
        .card_in_hand(P0, spell);
    let resolve = |s: &GameState| {
        let card = s.find_in_hand_named(P0, "Test Blight").unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
    };
    let cost_candidates = |s: &GameState| {
        let pinger = s.find_on_battlefield_named(P0, "Pinger").unwrap();
        queries::cost_choices(s, P0, pinger, &[Cost::blight(1)])[0]
            .candidates
            .clone()
    };

    // Alone, it leaves no way to blight.
    let s = position.clone().build();
    assert_eq!(cost_candidates(&s), vec![]);
    let s = resolve(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.player(P0).life, 25);

    // Others can be chosen, one that can't have +1/+1 counters among them.
    let s = position
        .permanent(P0, sturdy("Stunted", CounterKind::PlusOnePlusOne))
        .permanent(P0, named("Plain"))
        .build();
    let find = |name: &str| s.find_on_battlefield_named(P0, name).unwrap();
    let blightable = vec![find("Stunted"), find("Plain")];
    assert_eq!(cost_candidates(&s), blightable);
    let asked = resolve(&s);
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Blight { candidates, .. },
        ..
    }) = &asked.pending
    else {
        panic!("expected a blight choice: {:?}", asked.pending)
    };
    assert_eq!(*candidates, blightable);
}

/// Rule 118.8b: "As an additional cost to cast this spell, you may blight
/// 1": chosen with `AdditionalCost::OptionalCost`; "if this spell's
/// additional cost was paid" knows.
#[test]
fn optional_blight_additional_cost() {
    let spell = CardDefinition::instant(
        OracleId::new("test-opt-blight"),
        "Test Optional Blight",
        "{0}",
    )
    .with_ability(Ability::OptionalAdditionalCost(Cost::blight(1)))
    .spell(
        vec![],
        Effect::when(Condition::AdditionalCostPaid, Effect::gain_life(4)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL])
        .card_in_hand(P0, spell)
        .build();
    let card = s.find_in_hand_named(P0, "Test Optional Blight").unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let life = s.player(P0).life;
    let paid = Payment {
        additional: vec![AdditionalCost::OptionalCost, AdditionalCost::Blight(angel)],
        ..Payment::default()
    };
    let p = resolve_top(&cast_from(&s, P0, card, vec![], paid).unwrap());
    assert_eq!(minus_counters(&p, angel), 1);
    assert_eq!(p.player(P0).life, life + 4);
    let n = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(n.player(P0).life, life);
    let half = Payment {
        additional: vec![AdditionalCost::OptionalCost],
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, card, vec![], half).is_err(),
        "nothing blighted"
    );
    let stray = Payment {
        additional: vec![AdditionalCost::Blight(angel)],
        ..Payment::default()
    };
    assert!(
        cast_from(&s, P0, card, vec![], stray).is_err(),
        "cost not chosen"
    );
}

fn elemental(name: &str) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{R}",
        &["Elemental"],
        1,
        1,
    )
}

/// Rule 701.4a as part of a flashback cost ("Flashback—{0}, Behold two
/// Elementals"): two different Elementals, from hand or battlefield;
/// one, or the same one twice, doesn't pay.
#[test]
fn behold_n_as_part_of_a_flashback_cost() {
    let spell = CardDefinition::sorcery(OracleId::new("test-behold-two"), "Test Behold Two", "{9}")
        .with_ability(Ability::flashback("{0}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::Behold {
            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental"),
            count: 2,
            exile: false,
        }))
        .spell(vec![], Effect::gain_life(3));
    let s = Scenario::new()
        .permanent(P0, elemental("Ember One"))
        .card_in_hand(P0, elemental("Ember Two"))
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Red, 9)
        .build();
    // Cast it once from hand, so it's in the graveyard to be flashed back.
    let card = s.find_in_hand_named(P0, "Test Behold Two").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let gy = s.find_in_graveyard_named(P0, "Test Behold Two").unwrap();
    let one = s.find_on_battlefield_named(P0, "Ember One").unwrap();
    let two = s.find_in_hand_named(P0, "Ember Two").unwrap();
    let pay = |ids: &[ObjectId]| Payment {
        additional: ids.iter().map(|id| AdditionalCost::Behold(*id)).collect(),
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::default()
    };
    assert!(cast_from(&s, P0, gy, vec![], pay(&[one])).is_err());
    assert!(cast_from(&s, P0, gy, vec![], pay(&[one, one])).is_err());
    let life = s.player(P0).life;
    let s = resolve_top(&cast_from(&s, P0, gy, vec![], pay(&[one, two])).unwrap());
    assert_eq!(s.player(P0).life, life + 3);
    assert!(
        s.find_in_hand_named(P0, "Ember Two").is_some(),
        "revealed, not moved"
    );
}

/// Rule 701.4a as an instruction: "You may behold an Elemental. If you
/// do, you gain 2 life": with one, the player may behold it or not;
/// without, nothing is asked.
#[test]
fn behold_as_an_instruction() {
    let spell = CardDefinition::sorcery(
        OracleId::new("test-behold-effect"),
        "Test Behold Effect",
        "{0}",
    )
    .spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Behold {
                filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Elemental"),
            },
            then: Some(Box::new(Effect::gain_life(2))),
            otherwise: None,
        },
    );
    let s = Scenario::new()
        .card_in_hand(P0, elemental("Ember One"))
        .card_in_hand(P0, spell.clone())
        .build();
    let card = s.find_in_hand_named(P0, "Test Behold Effect").unwrap();
    let ember = s.find_in_hand_named(P0, "Ember One").unwrap();
    let life = s.player(P0).life;
    let asked = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        &asked.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Behold { .. },
            ..
        })
    ));
    let beheld = choose(&asked, P0, vec![ember]);
    assert_eq!(beheld.player(P0).life, life + 2);
    assert!(log_names(&beheld, P1, "Ember One"), "701.4a: revealed");
    assert_eq!(choose(&asked, P0, vec![]).player(P0).life, life);
    let none = Scenario::new().card_in_hand(P0, spell).build();
    let card = none.find_in_hand_named(P0, "Test Behold Effect").unwrap();
    let n = resolve_top(&cast_from(&none, P0, card, vec![], Payment::default()).unwrap());
    assert!(n.pending.is_none());
    assert_eq!(n.player(P0).life, life);
}

/// Rule 701.25a: "surveil X" with X determined as it resolves (here the X
/// paid for the spell).
#[test]
fn surveil_x_looks_at_x_cards() {
    let spell = CardDefinition::instant(OracleId::new("test-surveil-x"), "Test Surveil", "{X}{U}")
        .spell(vec![], Effect::Surveil(Amount::X));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[SWAMP, ISLAND, MOUNTAIN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let id = OracleId::new("test-surveil-x");
    let s = resolve_top(&cast_x(&s, P0, &id, vec![], 2, Payment::from_pool()));
    let Some(Decision::EffectChoice {
        choice: EffectChoice::Surveil { looked },
        ..
    }) = s.pending.clone()
    else {
        panic!("expected a surveil, got {:?}", s.pending);
    };
    assert_eq!(looked.len(), 2);
}

/// Rule 701.66b: "whenever you earthbend" triggers as the earthbend's
/// delayed triggered ability is created (`GameEvent::Bent`, which the
/// history records for "if you've earthbent this turn").
#[test]
fn earthbending_is_an_event() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-bend-watcher"), "Watcher", "{G}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::bent(Who::You, Bending::Earth)),
            vec![],
            Effect::draw(1),
        ));
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P0, &[FOREST])
        .hand(P0, &[ROCKALANCHE])
        .library(P0, &[ISLAND])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &ROCKALANCHE,
        vec![Target::Object(forest)],
        Payment::from_pool(),
    ));
    assert!(s.history.this_turn.iter().any(|e| matches!(
        e,
        GameEvent::Bent {
            player: P0,
            bending: Bending::Earth
        }
    )));
    assert_eq!(s.stack.len(), 1, "the earthbend trigger");
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Rules 701.47a / 701.47c: amassing with an Army already there creates no
/// token; the chosen Army gets the counters, becomes a Goblin in addition
/// to its other types, and is "the amassed Army" for what follows.
#[test]
fn amass_uses_an_existing_army_and_makes_it_the_subtype() {
    let zombie_army = CardDefinition::creature(
        OracleId::new("test-zombie-army"),
        "Zombie Army",
        "{B}",
        &["Zombie", "Army"],
        1,
        1,
    );
    let spell = CardDefinition::sorcery(OracleId::new("test-amass"), "Test Amass", "{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::amass_you("Goblin", 1).named("army"),
            Effect::gain_keyword(Objects::named("army"), Keyword::Flying),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, zombie_army)
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Black, 1)
        .build();
    let army = s.find_on_battlefield_named(P0, "Zombie Army").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-amass"),
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield_named(P0, "Goblin Army Token")
            .is_none()
    );
    assert_eq!(s.power(army), Some(2));
    let subtypes = s.characteristics(army).unwrap().subtypes;
    assert!(subtypes.iter().any(|t| t == "Goblin"));
    assert!(subtypes.iter().any(|t| t == "Zombie"));
    assert!(s.has_keyword(army, Keyword::Flying), "the amassed Army");
}

/// Rule 701.47a: "its controller amasses": another player amasses, the
/// Army token being theirs.
#[test]
fn another_player_amasses() {
    let spell = CardDefinition::sorcery(OracleId::new("test-amass-opp"), "Test Amass", "{B}")
        .spell(
            vec![],
            Effect::amass(PlayerRef::EachOpponent, "Goblin", Amount::Fixed(3)),
        );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-amass-opp"),
        vec![],
        Payment::from_pool(),
    ));
    assert!(
        s.find_on_battlefield_named(P0, "Goblin Army Token")
            .is_none()
    );
    let army = s
        .find_on_battlefield_named(P1, "Goblin Army Token")
        .unwrap();
    assert_eq!(s.power(army), Some(3));
}

/// Rules 701.70 / 701.70a: recruit draws, discards, and makes a Human Soldier only
/// for a nonland discard; the player chooses the discard.
#[test]
fn recruit_makes_a_soldier_for_a_nonland_discard() {
    let spell = CardDefinition::sorcery(OracleId::new("test-recruit"), "Test Recruit", "{W}")
        .spell(vec![], Effect::recruit());
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .hand(P0, &[BEAR_CUB])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-recruit"),
        vec![],
        Payment::from_pool(),
    ));
    let forest = s.find_in_hand(P0, &FOREST).expect("drew the Forest");
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let land = choose(&s, P0, vec![forest]);
    assert!(
        land.find_on_battlefield_named(P0, "Human Soldier Token")
            .is_none()
    );
    let nonland = choose(&s, P0, vec![cub]);
    assert!(
        nonland
            .find_on_battlefield_named(P0, "Human Soldier Token")
            .is_some()
    );
}

/// Rules 701.60a / 701.60d: a suspected creature stays suspected until an
/// effect ends it or it leaves the battlefield (a new object, 400.7);
/// suspecting it again changes nothing.
#[test]
fn suspected_until_it_leaves_or_an_effect_ends_it() {
    let spell = |id: &str, suspected: bool| {
        CardDefinition::instant(OracleId::new(id), id, "{R}").spell(
            vec![TargetSpec::creature()],
            Effect::Suspect {
                what: Objects::Target(0),
                suspected,
            },
        )
    };
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, spell("suspect-a", true))
        .card_in_hand(P0, spell("suspect-b", true))
        .card_in_hand(P0, spell("clear", false))
        .hand(P0, &[UNSUMMON])
        .mana(P0, ManaType::Red, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let target = vec![Target::Object(bear)];
    let cast_one = |s: &GameState, id: &str| {
        resolve_top(&cast(
            s,
            P0,
            &OracleId::new(id),
            target.clone(),
            Payment::from_pool(),
        ))
    };
    let s = cast_one(&s, "suspect-a");
    assert!(s.object(bear).unwrap().suspected);
    assert!(s.has_keyword(bear, Keyword::Menace));
    let again = cast_one(&s, "suspect-b");
    assert!(again.object(bear).unwrap().suspected);
    let cleared = cast_one(&s, "clear");
    assert!(!cleared.object(bear).unwrap().suspected);
    assert!(!cleared.has_keyword(bear, Keyword::Menace));

    // Returned to hand and cast again, it's a new object, not suspected.
    let s = resolve_top(&cast(
        &s,
        P0,
        &UNSUMMON,
        target.clone(),
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Rules 701.60a / 101.2: a creature that "can't become suspected"
/// (`Restriction::CantBecomeSuspected`) isn't suspected by an instruction
/// to suspect it; an effect ending suspicion still works.
#[test]
fn a_creature_that_cant_become_suspected_isnt() {
    let suspect = CardDefinition::instant(OracleId::new("suspect"), "suspect", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::suspect(Objects::Target(0)),
    );
    let guarded = CardDefinition::creature(OracleId::new("guarded"), "Guarded", "{1}", &[], 2, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBecomeSuspected,
        }));
    let s = Scenario::new()
        .permanent(P0, guarded)
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, suspect.clone())
        .mana(P0, ManaType::Red, 1)
        .build();
    let guarded = s.find_on_battlefield_named(P0, "Guarded").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast_at = |target: ObjectId| {
        resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("suspect"),
            vec![Target::Object(target)],
            Payment::from_pool(),
        ))
    };
    let after = cast_at(guarded);
    assert!(!after.object(guarded).unwrap().suspected);
    assert!(!after.has_keyword(guarded, Keyword::Menace));
    let after = cast_at(bear);
    assert!(after.object(bear).unwrap().suspected);
}

/// Rules 701.64 / 701.64a-b / 702.186b: harnessing is a designation; an ∞ ability
/// works only while its permanent is harnessed.
#[test]
fn infinity_abilities_work_only_while_harnessed() {
    let stone = CardDefinition::artifact(OracleId::new("test-stone"), "Stone", "{1}")
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::Harness(Objects::This))
                .with_text("{T}: Harness Stone."),
        )
        .with_ability(Ability::infinity(Ability::grant(
            ObjectFilter::creature().you_control(),
            Keyword::Flying,
        )));
    let s = Scenario::new()
        .permanent(P0, stone)
        .battlefield(P0, &[BEAR_CUB])
        .build();
    let stone = s.find_on_battlefield_named(P0, "Stone").unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(!s.has_keyword(bear, Keyword::Flying));
    let s = resolve_top(&activate(&s, P0, stone, 0, vec![], Payment::default()).unwrap());
    assert!(s.object(stone).unwrap().harnessed);
    assert!(s.has_keyword(bear, Keyword::Flying), "the ∞ static ability");
}

/// An instant with this effect and one creature target, for connive tests.
fn connive_spell(id: &str, effect: Effect) -> CardDefinition {
    CardDefinition::instant(OracleId::new(id), id, "{U}")
        .spell(vec![TargetSpec::creature()], effect)
}

/// Rule 701.50a: a permanent connives for its controller, whoever made it
/// connive: the opponent's creature has its controller draw and discard.
#[test]
fn another_players_permanent_connives_for_its_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(
            P0,
            connive_spell("c1", Effect::connive_objects(Objects::Target(0))),
        )
        .library(P1, &[SAVANNAH_LIONS])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("c1"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "P1 drew and discarded"
    );
    assert_eq!(s.player(P0).library.len(), 1, "P0 didn't draw");
    assert_eq!(s.power(bear), Some(3));
}

/// Rule 701.50d: connive N draws N, discards N, and puts a counter for
/// each nonland card discarded; 701.50e: connive 0 does nothing.
#[test]
fn connive_n_on_a_target() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(
            P0,
            connive_spell(
                "c2",
                Effect::connive_objects_n(Objects::Target(0), Amount::Fixed(2)),
            ),
        )
        .card_in_hand(
            P0,
            connive_spell(
                "c0",
                Effect::connive_objects_n(Objects::Target(0), Amount::Fixed(0)),
            ),
        )
        .library(P0, &[FOREST, SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 2)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let cast_it = |s: &GameState, id: &str| {
        resolve_top(&cast(
            s,
            P0,
            &OracleId::new(id),
            vec![Target::Object(bear)],
            Payment::from_pool(),
        ))
    };
    let none = cast_it(&s, "c0");
    assert_eq!(none.player(P0).library.len(), 2);
    assert!(
        !none
            .history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Connived { .. })),
        "no connive event"
    );
    // The two drawn cards are the whole hand besides "c0": both go.
    let s = cast_it(&s, "c2");
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let lions = s.find_in_hand(P0, &SAVANNAH_LIONS).unwrap();
    let s = choose(&s, P0, vec![forest, lions]);
    assert_eq!(s.power(bear), Some(3), "one nonland card: one counter");
}

/// Rules 701.50b / 701.50f: a permanent that left the battlefield connives
/// by its last known information: its last controller draws and discards,
/// it gets no counter, and it still connived.
#[test]
fn connive_uses_last_known_information() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-connive-watch"), "Watch", "{U}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Connived)),
            vec![],
            Effect::gain_life(1),
        ));
    let spell = connive_spell(
        "c3",
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::connive_objects(Objects::Target(0)),
        ]),
    );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, spell)
        .library(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("c3"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert!(
        s.find_in_graveyard(P1, &SAVANNAH_LIONS).is_some(),
        "its last controller"
    );
    assert!(
        s.history
            .this_turn
            .iter()
            .any(|e| matches!(e, GameEvent::Connived { player: P1, .. }))
    );
}

/// Rule 701.50c: permanents instructed to connive at the same time connive
/// one at a time, their controllers in APNAP order.
#[test]
fn several_connive_in_apnap_order() {
    let spell = CardDefinition::sorcery(OracleId::new("c4"), "All Connive", "{U}").spell(
        vec![],
        Effect::connive_objects(Objects::Matching(ObjectFilter::creature())),
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .card_in_hand(P1, spell)
        .hand(P0, &[FOREST])
        .hand(P1, &[FOREST])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .mana(P1, ManaType::Blue, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P1,
        &OracleId::new("c4"),
        vec![],
        Payment::from_pool(),
    ));
    let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() else {
        panic!("expected a discard, got {:?}", s.pending);
    };
    assert_eq!(player, P1, "the active player's creature first");
    assert_eq!(s.player(P0).hand.len(), 1, "P0 hasn't drawn yet");
}

/// Rules 701.3 / 701.3a: "attach any number of target Equipment to target
/// creature" attaches each; 701.3b: one already attached to it does
/// nothing, so it doesn't count as having become attached ("gain 1 life
/// for each Equipment attached this way").
#[test]
fn attach_each_equipment_counting_those_that_became_attached() {
    let rally = CardDefinition::sorcery(OracleId::new("test-rally"), "Test Rally", "{0}").spell(
        vec![
            TargetSpec::creature().you_control(),
            TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                .any_number()
                .separate_word(),
        ],
        Effect::seq(vec![
            Effect::Attach {
                what: Objects::EachTarget,
                to: Objects::Target(0),
            }
            .named("attached"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("attached"),
            },
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, rally)
        .battlefield(P0, &[BEAR_CUB, FIRESHRIEKER])
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let shriekers: Vec<ObjectId> = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Fireshrieker")
        .collect();
    let attached = shriekers
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().attached_to == Some(bear))
        .unwrap();
    let loose = shriekers
        .iter()
        .copied()
        .find(|id| *id != attached)
        .unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-rally"),
        vec![
            Target::Object(bear),
            Target::Object(attached),
            Target::Object(loose),
        ],
        Payment::from_pool(),
    ));
    assert_eq!(s.object(loose).unwrap().attached_to, Some(bear));
    assert_eq!(s.object(attached).unwrap().attached_to, Some(bear));
    assert_eq!(s.player(P0).life, 21, "only the loose one became attached");
}

/// An Equipment with "equipped creature gets +2/+0" and "whenever this
/// Equipment becomes unattached from a permanent, you gain 1 life".
fn test_blade() -> CardDefinition {
    CardDefinition::equipment(OracleId::new("test-blade"), "Test Blade", "{1}", "{1}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::triggered(
            Trigger::BecomesUnattached,
            vec![],
            Effect::gain_life(1),
        ))
}

/// Rule 701.3d: "unattach target Equipment": it stays on the battlefield
/// attached to nothing, and what it gave the creature is gone.
#[test]
fn unattach_leaves_the_equipment_on_the_battlefield_attached_to_nothing() {
    let strip = CardDefinition::sorcery(OracleId::new("test-strip"), "Test Strip", "{0}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Equipment"),
        )],
        Effect::Unattach(Objects::Target(0)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, strip)
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &FIRESHRIEKER, P0, &BEAR_CUB)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield(P0, &FIRESHRIEKER).unwrap();
    assert!(s.has_keyword(bear, Keyword::DoubleStrike));
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-strip"),
        vec![Target::Object(blade)],
        Payment::from_pool(),
    ));
    let obj = s.object(blade).expect("still on the battlefield");
    assert!(obj.is_on_battlefield());
    assert_eq!(obj.attached_to, None);
    assert!(!s.has_keyword(bear, Keyword::DoubleStrike));
}

/// Rules 603.7c / 701.3d: "you may attach an Equipment you control to
/// target creature. If you do, unattach it at the beginning of the next
/// end step": the delayed ability refers to the chosen Equipment.
#[test]
fn a_delayed_ability_unattaches_the_equipment_chosen_before_it() {
    let lend = CardDefinition::sorcery(OracleId::new("test-lend"), "Test Lend", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::Attach {
                what: Objects::named("chosen"),
                to: Objects::Target(0),
            }
            .named("attached"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("attached"),
                    n: 1,
                },
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::Unattach(Objects::named("chosen")),
                ),
            ),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, lend)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, test_blade())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let blade = s.find_on_battlefield_named(P0, "Test Blade").unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-lend"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![blade]);
    assert_eq!(s.object(blade).unwrap().attached_to, Some(bear));
    assert_eq!(s.delayed_triggers.len(), 1);
    let s = advance_until(&s, |s| s.turn.step == Step::End && s.stack.is_empty());
    assert_eq!(s.object(blade).unwrap().attached_to, None);
    assert!(s.object(blade).unwrap().is_on_battlefield());
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.player(P0).life, 21, "it became unattached (603.10c)");
}

// ----- Endure (701.63) --------------------------------------------------------

fn spirits(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.permanents()
        .filter(|o| o.card.name == "Spirit Token" && o.card.is_token && o.controller == player)
        .map(|o| o.id)
        .collect()
}

/// "Target creature endures 2."
fn endure_spell() -> CardDefinition {
    CardDefinition::instant(OracleId::new("test-endure-two"), "Test Endure", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::endure(Objects::Target(0), Amount::Fixed(2)),
    )
}

/// Rule 701.63a: the permanent's controller chooses: N +1/+1 counters on
/// it ...
#[test]
fn endure_puts_counters_on_the_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, endure_spell())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spell = s.find_in_hand_named(P0, "Test Endure").unwrap();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChoiceOf { .. },
            ..
        })
    ));
    let s = option(&s, P0, 0);
    assert_eq!(s.power(bear), Some(4));
    assert!(spirits(&s, P0).is_empty());
}

/// ... or an N/N white Spirit creature token (111.4).
#[test]
fn endure_creates_an_n_by_n_spirit() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(P0, endure_spell())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spell = s.find_in_hand_named(P0, "Test Endure").unwrap();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!(s.power(bear), Some(2));
    let tokens = spirits(&s, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(s.power(tokens[0]), Some(2));
    assert_eq!(s.toughness(tokens[0]), Some(2));
    let card = &s.object(tokens[0]).unwrap().card;
    assert_eq!(card.colors, vec![Color::White]);
    assert!(card.has_subtype("Spirit"));
}

/// Rule 701.63a: "that permanent's controller" chooses and creates the
/// token, not the controller of the instruction.
#[test]
fn endure_is_chosen_by_the_permanents_controller() {
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, endure_spell())
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let spell = s.find_in_hand_named(P0, "Test Endure").unwrap();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice { player: P1, .. })
    ));
    let s = option(&s, P1, 1);
    assert_eq!(spirits(&s, P1).len(), 1);
    assert!(spirits(&s, P0).is_empty());
}

/// Rules 701.63a / 113.7a: a permanent that has left the battlefield can't
/// get counters, so its controller creates the token, without a choice.
#[test]
fn endure_after_the_permanent_left_creates_the_token() {
    let destroy =
        CardDefinition::instant(OracleId::new("test-endure-destroy"), "Test Destroy", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        );
    let s = Scenario::new()
        .hand(P0, &[FORTRESS_KIN_GUARD])
        .card_in_hand(P0, destroy)
        .mana(P0, ManaType::White, 2)
        .build();
    let s = cast(&s, P0, &FORTRESS_KIN_GUARD, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    assert_eq!(s.stack.len(), 1, "its enters trigger");
    let guard = s.find_on_battlefield(P0, &FORTRESS_KIN_GUARD).unwrap();
    let destroy = s.find_in_hand_named(P0, "Test Destroy").unwrap();
    let s = cast_from(
        &s,
        P0,
        destroy,
        vec![Target::Object(guard)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &FORTRESS_KIN_GUARD).is_none());
    let s = resolve_top(&s);
    assert!(s.pending.is_none(), "no choice");
    let tokens = spirits(&s, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(s.power(tokens[0]), Some(1));
}

/// Rule 701.63b: endure 0 does nothing: no counters, no token, no choice.
#[test]
fn endure_zero_does_nothing() {
    let s = Scenario::new()
        .battlefield(P0, &[KRUMAR_INITIATE, SWAMP])
        .build();
    let initiate = s.find_on_battlefield(P0, &KRUMAR_INITIATE).unwrap();
    let swamp = s.find_on_battlefield(P0, &SWAMP).unwrap();
    let index = ability_index(&s, initiate, "endures X");
    let s = activate_x(&s, P0, initiate, index, vec![], Payment::tap(&[swamp]), 0).unwrap();
    let s = resolve_top(&s);
    assert!(s.pending.is_none());
    assert_eq!(s.power(initiate), Some(2));
    assert!(spirits(&s, P0).is_empty());
    assert_eq!(s.player(P0).life, 20);
}

// ----- Can't be sacrificed (701.21a, 101.2) -----------------------------------

/// "Creatures you control can't be sacrificed."
fn sacrifice_warden() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-sacrifice-warden"),
        "Test Sacrifice Warden",
        "{2}",
        &["Cleric"],
        0,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().you_control(),
        restriction: Restriction::CantBeSacrificed,
    }))
}

/// "Sacrifice a creature: You gain 1 life."
fn sacrifice_altar() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-sacrifice-altar"), "Test Altar", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Sacrifice a creature: You gain 1 life."),
        )
}

/// Rules 701.21a / 101.2: an instruction to sacrifice a permanent that
/// can't be sacrificed does nothing to it.
#[test]
fn a_permanent_that_cant_be_sacrificed_ignores_sacrifice_instructions() {
    let sacrifice_it = CardDefinition::instant(
        OracleId::new("test-sacrifice-it"),
        "Test Sacrifice It",
        "{0}",
    )
    .spell(
        vec![TargetSpec::creature().you_control()],
        Effect::sacrifice(Objects::Target(0)),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, sacrifice_warden())
        .card_in_hand(P0, sacrifice_it)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert!(s.cant_be_sacrificed(bear));
    let spell = s.find_in_hand_named(P0, "Test Sacrifice It").unwrap();
    let s = cast_from(
        &s,
        P0,
        spell,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.object(bear).unwrap().is_on_battlefield());
}

/// Rule 701.21a: a player can sacrifice only a permanent they control —
/// "sacrifice it" from a spell you control does nothing to a creature
/// another player controls; "its controller sacrifices it" sacrifices it
/// whoever controls it; "target player sacrifices" only what they control.
#[test]
fn a_player_can_sacrifice_only_what_they_control() {
    let sacrifice_it = |name: &str, effect: Effect| {
        CardDefinition::instant(OracleId::new(name), name, "{0}")
            .spell(vec![TargetSpec::creature()], effect)
    };
    let s = Scenario::new()
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(
            P0,
            sacrifice_it("Test Sacrifice", Effect::sacrifice(Objects::Target(0))),
        )
        .card_in_hand(
            P0,
            sacrifice_it(
                "Test Its Controller Sacrifices",
                Effect::its_controller_sacrifices(Objects::Target(0)),
            ),
        )
        .build();
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let cast_named = |name: &str| {
        let spell = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(
            &cast_from(
                &s,
                P0,
                spell,
                vec![Target::Object(bear)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let after = cast_named("Test Sacrifice");
    assert!(
        after.object(bear).is_some_and(|o| o.is_on_battlefield()),
        "you can't sacrifice a creature you don't control"
    );
    let after = cast_named("Test Its Controller Sacrifices");
    assert_eq!(after.player(P1).graveyard.len(), 1, "its controller does");
}

/// Rule 701.21a: "target player sacrifices [these]" sacrifices only the
/// ones that player controls.
#[test]
fn a_target_player_sacrifices_only_their_own() {
    let purge = CardDefinition::sorcery(OracleId::new("test-purge"), "Test Purge", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::sacrifice_by(
            Objects::Matching(ObjectFilter::creature()),
            PlayerRef::Target(0),
        ),
    );
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[BEAR_CUB])
        .card_in_hand(P0, purge)
        .build();
    let spell = s.find_in_hand_named(P0, "Test Purge").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            spell,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P1, &BEAR_CUB).is_none());
}

/// Rules 701.21a / 101.2: "each opponent sacrifices a creature": a creature
/// that can't be sacrificed isn't among the choices; with none other,
/// nothing is sacrificed.
#[test]
fn an_edict_skips_what_cant_be_sacrificed() {
    let edict = CardDefinition::instant(OracleId::new("test-edict"), "Test Edict", "{0}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::creature(),
            count: Amount::Fixed(1),
        },
    );
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, sacrifice_warden())
        .card_in_hand(P1, edict)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let spell = s.find_in_hand_named(P1, "Test Edict").unwrap();
    let s = resolve_top(&cast_from(&s, P1, spell, vec![], Payment::from_pool()).unwrap());
    assert!(s.pending.is_none());
    assert!(s.object(bear).unwrap().is_on_battlefield());
    assert!(s.player(P0).graveyard.is_empty());
}

/// Rules 701.21a / 101.2 / 118.3: a permanent that can't be sacrificed
/// can't pay a sacrifice cost; another one can.
#[test]
fn a_permanent_that_cant_be_sacrificed_cant_pay_a_sacrifice_cost() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, sacrifice_warden())
        .permanent(P0, sacrifice_altar())
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let altar = s.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let index = ability_index(&s, altar, "Sacrifice a creature");
    let payment = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear)],
        ..Payment::from_pool()
    };
    assert!(activate(&s, P0, altar, index, vec![], payment.clone()).is_err());
    // Without the warden, the same payment works.
    let s2 = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .permanent(P0, sacrifice_altar())
        .build();
    let bear2 = s2.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let altar2 = s2.find_on_battlefield_named(P0, "Test Altar").unwrap();
    let payment2 = Payment {
        additional: vec![AdditionalCost::Sacrifice(bear2)],
        ..Payment::from_pool()
    };
    assert!(activate(&s2, P0, altar2, index, vec![], payment2).is_ok());
}

// ----- Counter (701.6) --------------------------------------------------------

/// "Counter target spell. If a permanent spell is countered this way,
/// exile it instead of putting it into its owner's graveyard. You may cast
/// that card without paying its mana cost for as long as it remains
/// exiled."
fn exiling_counter() -> CardDefinition {
    CardDefinition::instant(
        OracleId::new("test-exiling-counter"),
        "Exiling Counter",
        "{U}",
    )
    .spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES)),
            }
            .named("countered"),
            Effect::MayPlay {
                what: Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("countered")),
                ),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: true,
                cast_only: true,
                terms: PlayTerms::default(),
            },
        ]),
    )
}

/// Rules 701.6a / 614.1a: a permanent spell countered this way is exiled
/// instead of put into its owner's graveyard; 400.7j: the rest of the
/// effect finds the card it became, which may then be cast for free.
#[test]
fn a_countered_permanent_spell_can_be_exiled_instead_and_found_again() {
    let s = Scenario::new()
        .hand(P0, &[BEAR_CUB])
        .card_in_hand(P0, exiling_counter())
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    let bear_spell = spell_at(&s, 0);
    let counter = s.find_in_hand_named(P0, "Exiling Counter").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            counter,
            vec![Target::Object(bear_spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.stack.is_empty());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_none());
    let bear = exiled(&s, &BEAR_CUB);
    // Cast from exile without paying its mana cost.
    let s = resolve_top(&cast_from(&s, P0, bear, vec![], free()).unwrap());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rule 701.6a: a spell that isn't a permanent spell goes to its owner's
/// graveyard as usual, and can't be cast from there.
#[test]
fn a_countered_nonpermanent_spell_goes_to_the_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .card_in_hand(P0, exiling_counter())
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let bolt_spell = spell_at(&s, 0);
    let counter = s.find_in_hand_named(P0, "Exiling Counter").unwrap();
    let s = resolve_top(
        &cast_from(
            &s,
            P0,
            counter,
            vec![Target::Object(bolt_spell)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 20);
    let bolt = s.find_in_graveyard(P0, &LIGHTNING_BOLT).unwrap();
    assert!(s.play_permissions.iter().all(|p| p.card != bolt));
    assert!(cast_from(&s, P0, bolt, vec![Target::Player(P1)], free()).is_err());
}

/// Rule 705.2: "Flip a coin. If you win the flip, ... If you lose the
/// flip, ...": exactly one of the two happens, and over many flips both do
/// (the game's random number generator decides, 705.1).
#[test]
fn a_coin_flip_is_won_or_lost() {
    let gamble = CardDefinition::sorcery(OracleId::new("test-gamble"), "Test Gamble", "{0}").spell(
        vec![],
        Effect::flip_coin(Some(Effect::gain_life(1)), Some(Effect::gain_life(10))),
    );
    let (mut won, mut lost) = (0, 0);
    for seed in 0..20 {
        let s = Scenario::new()
            .seed(seed)
            .card_in_hand(P0, gamble.clone())
            .build();
        let card = s.find_in_hand_named(P0, "Test Gamble").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        match s.player(P0).life {
            21 => won += 1,
            30 => lost += 1,
            other => panic!("one outcome only, got life {other}"),
        }
    }
    assert!(won > 0 && lost > 0, "won {won}, lost {lost}");
}

/// "The first time you flip one or more coins each turn, those coins come
/// up heads and you win those flips."
fn two_headed() -> CardDefinition {
    CardDefinition::enchantment(OracleId::new("two-headed"), "Two-Headed", "{0}").with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::flipped_coins(Who::You),
                window: Window::ThisTurn,
            })),
            StaticAbility::CoinsComeUpHeads { who: Who::You },
        ),
    )
}

/// Rule 705.3: "those coins come up heads and you win those flips": the
/// first flip each turn is won whatever the coin says; the second is up to
/// the coin again (over many seeds, some are lost).
#[test]
fn an_effect_can_fix_the_first_coin_flip_each_turn() {
    let gamble = CardDefinition::sorcery(OracleId::new("test-gamble"), "Test Gamble", "{0}").spell(
        vec![],
        Effect::flip_coin(Some(Effect::gain_life(1)), Some(Effect::gain_life(10))),
    );
    let mut second_lost = 0;
    for seed in 0..20 {
        let s = Scenario::new()
            .seed(seed)
            .permanent(P0, two_headed())
            .card_in_hand(P0, gamble.clone())
            .card_in_hand(P0, gamble.clone())
            .build();
        let card = s.find_in_hand_named(P0, "Test Gamble").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, 21, "the first flip is won");
        let card = s.find_in_hand_named(P0, "Test Gamble").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        if s.player(P0).life == 31 {
            second_lost += 1;
        }
    }
    assert!(second_lost > 0, "the second flip is the coin's");
}

/// Rule 705.3 for "flip N coins": they all come up heads (`LastCount`).
#[test]
fn fixed_coins_all_come_up_heads() {
    let flips = CardDefinition::sorcery(OracleId::new("test-flips"), "Test Flips", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::flip_coins(5).named("wins"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("wins"),
            },
        ]),
    );
    for seed in 0..5 {
        let s = Scenario::new()
            .seed(seed)
            .permanent(P0, two_headed())
            .card_in_hand(P0, flips.clone())
            .build();
        let card = s.find_in_hand_named(P0, "Test Flips").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, 25);
    }
}

/// Rule 701.8a: a permanent destroyed but put into exile instead (rule
/// 614.6, Leyline of the Void) was still destroyed: "if a creature you
/// controlled was destroyed this way" sees it, judged as it last existed
/// (608.2h); an indestructible one wasn't.
#[test]
fn a_destroyed_permanent_exiled_instead_was_still_destroyed() {
    let smite = || {
        CardDefinition::instant(OracleId::new("test-smite"), "Test Smite", "{0}").spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Destroyed)
                            .object(ObjectFilter::creature().you_control()),
                        window: Window::ThisResolution,
                    },
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(3),
                    },
                ),
            ]),
        )
    };
    let run = |victim: &OracleId| {
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(victim))
            .battlefield(P1, &[LEYLINE_OF_THE_VOID])
            .card_in_hand(P0, smite())
            .build();
        let target = s.find_on_battlefield(P0, victim).unwrap();
        let spell = s.find_in_hand_named(P0, "Test Smite").unwrap();
        resolve_top(
            &cast_from(
                &s,
                P0,
                spell,
                vec![Target::Object(target)],
                Payment::from_pool(),
            )
            .unwrap(),
        )
    };
    let s = run(&GRIZZLY_BEARS);
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_none());
    assert!(s.exile.iter().any(|&id| {
        s.object(id)
            .is_some_and(|o| o.card.oracle_id == Some(GRIZZLY_BEARS))
    }));
    assert_eq!(s.player(P0).life, 23);
    let s = run(&ZETALPA_PRIMAL_DAWN);
    assert!(s.find_on_battlefield(P0, &ZETALPA_PRIMAL_DAWN).is_some());
    assert_eq!(s.player(P0).life, 20);
}

fn food() -> CardDefinition {
    cards::token(&cards::token_ids::FOOD).unwrap()
}

/// A creature with "whenever you forage, you gain 1 life".
fn forage_watcher() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-forage-watcher"),
        "Test Forage Watcher",
        "{0}",
        &["Squirrel"],
        1,
        1,
    )
    .with_ability(Ability::triggered(
        Trigger::forages(Who::You),
        vec![],
        Effect::gain_life(1),
    ))
}

fn exiling(ids: &[ObjectId]) -> Payment {
    Payment {
        additional: ids.iter().map(|id| AdditionalCost::Exile(*id)).collect(),
        ..Payment::default()
    }
}

fn sacrificing(id: ObjectId) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Sacrifice(id)],
        ..Payment::default()
    }
}

/// Rules 701.61 / 701.61a: "Forage" as an activation cost: exile three cards from
/// your graveyard or sacrifice a Food, the payer's choice; either is
/// foraging ("whenever you forage"). Two cards, an opponent's card or a
/// permanent that isn't a Food can't pay it.
#[test]
fn forage_as_a_cost_exiles_three_cards_or_sacrifices_a_food() {
    let forager = CardDefinition::artifact(OracleId::new("test-forager"), "Test Forager", "{0}")
        .with_ability(Ability::activated(
            vec![Cost::Forage],
            vec![],
            Effect::gain_life(3),
        ));
    let s = Scenario::new()
        .permanent(P0, forager)
        .permanent(P0, forage_watcher())
        .permanent(P0, food())
        .graveyard(P0, &[FOREST, ISLAND, SWAMP])
        .graveyard(P1, &[PLAINS])
        .build();
    let forager = s.find_on_battlefield_named(P0, "Test Forager").unwrap();
    let watcher = s
        .find_on_battlefield_named(P0, "Test Forage Watcher")
        .unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let mine = s.player(P0).graveyard.clone();
    let theirs = s.player(P1).graveyard[0];
    let e = activate(&s, P0, forager, 0, vec![], exiling(&mine)).unwrap();
    assert!(e.player(P0).graveyard.is_empty());
    assert_eq!(e.stack.len(), 2, "the ability and the forage trigger");
    let f = activate(&s, P0, forager, 0, vec![], sacrificing(food)).unwrap();
    assert!(f.find_on_battlefield_named(P0, "Food Token").is_none());
    assert_eq!(f.stack.len(), 2);
    assert!(activate(&s, P0, forager, 0, vec![], exiling(&mine[..2])).is_err());
    assert!(
        activate(
            &s,
            P0,
            forager,
            0,
            vec![],
            exiling(&[mine[0], mine[1], theirs])
        )
        .is_err()
    );
    assert!(activate(&s, P0, forager, 0, vec![], sacrificing(watcher)).is_err());
    assert!(activate(&s, P0, forager, 0, vec![], Payment::default()).is_err());
}

/// Rules 701.61a / 118.8: "As an additional cost to cast this spell, forage
/// or pay {B}": without anything named, the {B} is part of the total cost.
#[test]
fn forage_or_pay_is_an_additional_cost_with_a_choice() {
    let spell = CardDefinition::instant(
        OracleId::new("test-forage-spell"),
        "Test Forage Spell",
        "{0}",
    )
    .with_ability(Ability::AdditionalCost(Cost::ForageOrPay {
        mana: ManaCost::parse("{B}").unwrap(),
    }))
    .spell(vec![], Effect::gain_life(1));
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .permanent(P0, forage_watcher())
        .permanent(P0, food())
        .mana(P0, ManaType::Black, 1)
        .build();
    let card = s.find_in_hand_named(P0, "Test Forage Spell").unwrap();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let paid = cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap();
    assert_eq!(paid.player(P0).mana_pool.total(), 0, "paid {{B}}");
    assert_eq!(paid.stack.len(), 1, "no forage");
    let foraged = cast_from(&s, P0, card, vec![], sacrificing(food)).unwrap();
    assert_eq!(foraged.player(P0).mana_pool.total(), 1);
    assert_eq!(foraged.stack.len(), 2, "the spell and the forage trigger");
    let poor = Scenario::new()
        .card_in_hand(
            P0,
            CardDefinition::instant(
                OracleId::new("test-forage-spell"),
                "Test Forage Spell",
                "{0}",
            )
            .with_ability(Ability::AdditionalCost(Cost::ForageOrPay {
                mana: ManaCost::parse("{B}").unwrap(),
            }))
            .spell(vec![], Effect::gain_life(1)),
        )
        .build();
    let card = poor.find_in_hand_named(P0, "Test Forage Spell").unwrap();
    assert!(cast_from(&poor, P0, card, vec![], Payment::from_pool()).is_err());
}

/// Rules 701.61a / 118.12: "You may forage. If you do, ...": the payer
/// chooses how (exiling three cards from their graveyard or sacrificing a
/// Food) or declines; paying it is foraging. With neither possible,
/// nothing is asked.
#[test]
fn forage_as_it_resolves_is_the_payers_choice() {
    let sorcery = || {
        CardDefinition::sorcery(
            OracleId::new("test-forage-sorcery"),
            "Test Forage Sorcery",
            "{0}",
        )
        .spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Forage,
                then: Some(Box::new(Effect::gain_life(5))),
                otherwise: None,
            },
        )
    };
    let s = Scenario::new()
        .card_in_hand(P0, sorcery())
        .permanent(P0, forage_watcher())
        .permanent(P0, food())
        .graveyard(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let card = s.find_in_hand_named(P0, "Test Forage Sorcery").unwrap();
    let life = s.player(P0).life;
    let mine = s.player(P0).graveyard.clone();
    let food = s.find_on_battlefield_named(P0, "Food Token").unwrap();
    let asked = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert!(matches!(
        asked.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCost { ref options, .. },
            ..
        }) if options.len() == 2
    ));
    let exile = pay(&option(&asked, P0, 0), P0, Some(exiling(&mine)));
    assert_eq!(exile.player(P0).life, life + 5);
    assert!(
        exile
            .player(P0)
            .graveyard
            .iter()
            .all(|id| !mine.contains(id))
    );
    assert_eq!(exile.stack.len(), 1, "whenever you forage");
    let sac = choose(&option(&asked, P0, 1), P0, vec![food]);
    assert_eq!(sac.player(P0).life, life + 5);
    assert!(sac.find_on_battlefield_named(P0, "Food Token").is_none());
    assert_eq!(sac.stack.len(), 1, "whenever you forage");
    let declined = option(&asked, P0, 2);
    assert_eq!(declined.player(P0).life, life);
    assert!(declined.stack.is_empty());
    // Two cards and no Food: it can't be paid.
    let none = Scenario::new()
        .card_in_hand(P0, sorcery())
        .graveyard(P0, &[FOREST, ISLAND])
        .build();
    let card = none.find_in_hand_named(P0, "Test Forage Sorcery").unwrap();
    let n = resolve_top(&cast_from(&none, P0, card, vec![], Payment::default()).unwrap());
    assert!(n.pending.is_none());
    assert_eq!(n.player(P0).life, life);
}

/// A permanent that gains 1 life whenever a creature its controller controls
/// explores, 10 more when it explores a land card, 100 more for a nonland
/// card (rules 701.44a-b).
fn explore_watcher() -> CardDefinition {
    let mine = || ObjectFilter::creature().you_control();
    CardDefinition::enchantment(
        OracleId::new("test-explore-watcher"),
        "Test Explore Watcher",
        "{0}",
    )
    .with_ability(Ability::triggered(
        Trigger::explores(mine()),
        vec![],
        Effect::gain_life(1),
    ))
    .with_ability(Ability::triggered(
        Trigger::explores_card(mine(), true),
        vec![],
        Effect::gain_life(10),
    ))
    .with_ability(Ability::triggered(
        Trigger::explores_card(mine(), false),
        vec![],
        Effect::gain_life(100),
    ))
}

fn resolve_stack(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Rule 701.44b: a permanent explored once the process is complete, a land
/// card or a nonland card; with an empty library it still explored, neither
/// kind of card.
#[test]
fn exploring_is_an_event_with_the_card_explored() {
    let run = |library: &[OracleId]| {
        let s = Scenario::new()
            .permanent(P0, explore_watcher())
            .hand(P0, &[MERFOLK_BRANCHWALKER])
            .library(P0, library)
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast_and_resolve_creature(&s, &MERFOLK_BRANCHWALKER);
        let s = if s.pending.is_some() {
            choose(&s, P0, vec![])
        } else {
            s
        };
        resolve_stack(&s).player(P0).life - 20
    };
    assert_eq!(run(&[FOREST]), 11, "explored a land card");
    assert_eq!(run(&[BEAR_CUB]), 101, "explored a nonland card");
    assert_eq!(run(&[]), 1, "explored nothing");
}

/// Rule 701.44c: a permanent that left the battlefield before its ability
/// resolved still explores by its last known information: its controller
/// reveals, the nonland card may go to the graveyard, there's no counter to
/// put, and it explored.
#[test]
fn explore_after_the_explorer_left() {
    let s = Scenario::new()
        .permanent(P0, explore_watcher())
        .hand(P0, &[MERFOLK_BRANCHWALKER, LIGHTNING_BOLT])
        .library(P0, &[BEAR_CUB])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MERFOLK_BRANCHWALKER,
        vec![],
        Payment::from_pool(),
    ));
    let walker = s.find_on_battlefield(P0, &MERFOLK_BRANCHWALKER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(walker)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &MERFOLK_BRANCHWALKER).is_some());
    let s = resolve_top(&s);
    let cub = s.player(P0).library[0];
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(
        resolve_stack(&s).player(P0).life,
        121,
        "it explored a nonland card"
    );
}

/// Rule 614.1a: "If a creature you control would explore, instead you scry
/// 1, then that creature explores": the scry (a choice) comes first, then
/// the explore reveals the card the scry left on top.
#[test]
fn explore_replaced_by_scry_then_explore() {
    let twists = CardDefinition::enchantment(
        OracleId::new("test-scry-then-explore"),
        "Test Scry Then Explore",
        "{0}",
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Explore {
            what: ObjectFilter::creature().you_control(),
        },
        instead: Instead::EffectThenEvent(Box::new(Effect::scry(1))),
    }));
    let s = Scenario::new()
        .permanent(P0, twists)
        .hand(P0, &[MERFOLK_BRANCHWALKER])
        .library(P0, &[BEAR_CUB, FOREST])
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = cast_and_resolve_creature(&s, &MERFOLK_BRANCHWALKER);
    // The scry: the Cub goes to the bottom.
    let cub = s.player(P0).library[0];
    let s = choose(&s, P0, vec![cub]);
    // Then the explore reveals the Forest.
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let walker = s.find_on_battlefield(P0, &MERFOLK_BRANCHWALKER).unwrap();
    assert_eq!(s.power(walker), Some(2), "a land: no counter");
    assert!(s.pending.is_none());
}

/// A sorcery "Discover N", then `then`.
fn discover_sorcery(n: i32, then: Option<Effect>) -> CardDefinition {
    let mut effects =
        vec![Effect::discover(PlayerRef::Controller, Amount::Fixed(n)).named("discovered")];
    effects.extend(then);
    CardDefinition::sorcery(
        OracleId::new(format!("test-discover-{n}")),
        &format!("Test Discover {n}"),
        "{0}",
    )
    .spell(vec![], Effect::seq(effects))
}

/// "Whenever you discover, you gain life equal to the value": the amount of
/// the discover event is N (rule 701.57b).
fn discover_watcher() -> CardDefinition {
    CardDefinition::enchantment(
        OracleId::new("test-discover-watcher"),
        "Test Discover Watcher",
        "{0}",
    )
    .with_ability(Ability::triggered(
        Trigger::discovers(Who::You),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::EventAmount,
        },
    ))
}

fn cast_discover(s: &GameState, n: i32) -> GameState {
    let card = s
        .find_in_hand_named(P0, &format!("Test Discover {n}"))
        .unwrap();
    resolve_top(&cast_from(s, P0, card, vec![], Payment::default()).unwrap())
}

/// The card discover offers (rule 701.57a: cast it without paying its mana
/// cost, or not).
fn discovered(s: &GameState) -> ObjectId {
    match &s.pending {
        Some(Decision::EffectChoice {
            choice:
                EffectChoice::CastIfAble {
                    card,
                    free: true,
                    optional: true,
                    cost: None,
                    transformed: false,
                    face_down: false,
                    ..
                },
            ..
        }) => *card,
        other => panic!("expected the discover cast, got {other:?}"),
    }
}

/// Rules 701.57 / 701.57a: discover N exiles from the top until a nonland card with
/// mana value N or less; the player may cast it without paying its mana
/// cost, or else it goes to their hand; the rest go to the bottom. Rule
/// 701.57b: then they discovered (the event's amount is N).
#[test]
fn discover_casts_the_card_or_puts_it_into_hand() {
    let s = Scenario::new()
        .card_in_hand(P0, discover_sorcery(1, None))
        .permanent(P0, discover_watcher())
        .library(P0, &[FOREST, GRIZZLY_BEARS, SAVANNAH_LIONS, SWAMP])
        .build();
    let s = cast_discover(&s, 1);
    let hit = discovered(&s);
    assert_eq!(s.object(hit).unwrap().card.name, "Savannah Lions");
    assert_eq!(s.exile.len(), 3, "the Forest, the Bears and the Lions");

    // Cast: the Lions go on the stack, the rest to the bottom.
    let cast = cast_from(&s, P0, hit, vec![], free()).unwrap();
    assert!(cast.exile.is_empty());
    let library: Vec<String> = cast
        .player(P0)
        .library
        .iter()
        .map(|id| cast.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(library[0], "Swamp");
    assert_eq!(library.len(), 3);
    let cast = resolve_stack(&cast);
    assert!(cast.find_on_battlefield(P0, &SAVANNAH_LIONS).is_some());
    assert_eq!(cast.player(P0).life, 21, "discovered 1");

    // Declined: the Lions go to the hand.
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &SAVANNAH_LIONS).is_some());
    assert!(declined.exile.is_empty());
    assert_eq!(resolve_stack(&declined).player(P0).life, 21);
}

/// Rule 701.57a: the spell cast must have mana value N or less as it
/// results (601.2b-c: an Adventure by its own mana cost), whatever the card
/// in exile has: discover 1 finds Bofur (mana value 1) but can't cast
/// Concerted Care ({1}{W}); it can cast Bofur.
#[test]
fn discover_judges_the_resulting_spells_mana_value() {
    let s = Scenario::new()
        .card_in_hand(P0, discover_sorcery(1, None))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_discover(&s, 1);
    let hit = discovered(&s);
    assert!(cast_adventure(&s, P0, hit, vec![Target::Object(bears)], free()).is_err());
    let s = cast_from(&s, P0, hit, vec![], free()).unwrap();
    assert_eq!(s.stack.len(), 1, "Bofur");

    // Discover 2 may cast the Adventure.
    let s = Scenario::new()
        .card_in_hand(P0, discover_sorcery(2, None))
        .battlefield(P0, &[GRIZZLY_BEARS])
        .library(P0, &[BOFUR_RELIABLE_GUARDIAN_CONCERTED_CARE])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = cast_discover(&s, 2);
    let hit = discovered(&s);
    assert!(cast_adventure(&s, P0, hit, vec![Target::Object(bears)], free()).is_ok());
}

/// Rules 701.57b-c: with no nonland card of mana value N or less, every card
/// is exiled and put back on the bottom, there's no discovered card, and
/// the player still discovered. After a discover, the discovered card is
/// what it names (as it was in exile), and the count says
/// whether there was one ("if the discovered card's mana value is less
/// than 10, create ... equal to the difference").
#[test]
fn discover_without_a_card_and_the_discovered_card() {
    let mother_lode = |library: &[OracleId]| {
        let then = Effect::when(
            Condition::All(vec![
                Condition::AmountAtLeast {
                    amount: Amount::named("discovered"),
                    n: 1,
                },
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::Fixed(9)),
                        Box::new(Amount::Quantity {
                            of: Objects::named("discovered"),
                            what: Quantity::ManaValue,
                        }),
                    ),
                    n: 0,
                },
            ]),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Minus(
                    Box::new(Amount::Fixed(10)),
                    Box::new(Amount::Quantity {
                        of: Objects::named("discovered"),
                        what: Quantity::ManaValue,
                    }),
                ),
            },
        );
        Scenario::new()
            .card_in_hand(P0, discover_sorcery(10, Some(then)))
            .permanent(P0, discover_watcher())
            .library(P0, library)
            .build()
    };
    // Nothing found: the lands go back; no life from the spell.
    let s = cast_discover(&mother_lode(&[FOREST, SWAMP]), 10);
    assert!(s.pending.is_none());
    assert!(s.exile.is_empty());
    assert_eq!(s.player(P0).library.len(), 2);
    assert_eq!(resolve_stack(&s).player(P0).life, 30, "discovered 10");

    // Found Grizzly Bears (mana value 2), put into the hand: 8 life.
    let s = cast_discover(&mother_lode(&[FOREST, GRIZZLY_BEARS]), 10);
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).life, 28);
}

/// Rule 701.57a: "that player discovers X": another player discovers from
/// their own library and casts the card themselves.
#[test]
fn another_player_discovers() {
    let sorcery = CardDefinition::sorcery(
        OracleId::new("test-opponent-discovers"),
        "Test Opponent Discovers",
        "{0}",
    )
    .spell(
        vec![TargetSpec::player()],
        Effect::discover(PlayerRef::Target(0), Amount::Fixed(2)),
    );
    let s = Scenario::new()
        .card_in_hand(P0, sorcery)
        .library(P0, &[SAVANNAH_LIONS])
        .library(P1, &[FOREST, GRIZZLY_BEARS])
        .build();
    let card = s.find_in_hand_named(P0, "Test Opponent Discovers").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    let hit = discovered(&s);
    assert_eq!(s.object(hit).unwrap().card.name, "Grizzly Bears");
    assert!(matches!(s.pending, Some(Decision::EffectChoice { player, .. }) if player == P1));
    assert!(cast_from(&s, P0, hit, vec![], free()).is_err());
    let s = cast_from(&s, P1, hit, vec![], free()).unwrap();
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert_eq!(s.player(P0).library.len(), 1, "P0's library untouched");
}

/// Rule 701.13a: "exile cards from the top of your library until you exile
/// two nonland cards with mana value 4 or less": one at a time, stopping at
/// the second match (or when the library runs out); the exiled cards are
/// the last moved.
#[test]
fn exile_from_the_top_until_two_matching_cards() {
    let sorcery = |count: i32| {
        CardDefinition::sorcery(OracleId::new("test-exile-two"), "Test Exile Two", "{0}").spell(
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::MatchingCount {
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .not_type(CardType::Land)
                            .max_mana_value(4),
                        count: Amount::Fixed(count),
                    },
                    with_source: false,
                }
                .named("exiled"),
                // "Put them into your hand", to see which were exiled.
                Effect::ReturnToHand(Objects::named("exiled")),
            ]),
        )
    };
    let library = [
        FOREST,
        GRIZZLY_BEARS,
        SERRA_ANGEL,
        FOREST,
        SAVANNAH_LIONS,
        GRIZZLY_BEARS,
    ];
    let s = Scenario::new()
        .card_in_hand(P0, sorcery(2))
        .library(P0, &library)
        .build();
    let card = s.find_in_hand_named(P0, "Test Exile Two").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 5, "up to Savannah Lions");
    assert_eq!(s.player(P0).library.len(), 1);

    // The library runs out first.
    let s = Scenario::new()
        .card_in_hand(P0, sorcery(3))
        .library(P0, &[FOREST, GRIZZLY_BEARS, SERRA_ANGEL])
        .build();
    let card = s.find_in_hand_named(P0, "Test Exile Two").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(s.player(P0).hand.len(), 3);
    assert!(s.player(P0).library.is_empty());
}

/// Rules 701.22a / 608.2h: "scry X" looks at as many cards as X is when it
/// resolves (here the X paid for the spell); scry 0 looks at none.
#[test]
fn scry_x_looks_at_x_cards() {
    let spell = CardDefinition::sorcery(OracleId::new("test-scry-x"), "Scry X", "{X}")
        .spell(vec![], Effect::scry(Amount::X));
    let cast_with = |x: u32| {
        let s = Scenario::new()
            .card_in_hand(P0, spell.clone())
            .library(P0, &[FOREST, SWAMP, ISLAND, PLAINS])
            .mana(P0, ManaType::Colorless, x)
            .build();
        let card = s.find_in_hand_named(P0, "Scry X").unwrap();
        let action = GameAction::cast(P0, card)
            .payment(Payment::from_pool())
            .x(x)
            .build();
        resolve_top(&apply(&s, action, &ApplyFlags::NONE).unwrap())
    };
    let s = cast_with(3);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { looked },
            ..
        }) => assert_eq!(looked.len(), 3),
        other => panic!("expected a scry of three, got {other:?}"),
    }
    assert!(cast_with(0).pending.is_none(), "scry 0 asks nothing");
}

// ----- Learn (701.48) --------------------------------------------------------------------

/// "Learn." as a whole spell.
fn test_study() -> CardDefinition {
    CardDefinition::sorcery(OracleId::new("test-study"), "Test Study", "{0}")
        .spell(vec![], Effect::learn())
}

fn learning() -> Scenario {
    Scenario::new()
        .card_in_hand(P0, test_study())
        .library(P0, &[ISLAND])
        .sideboard(P0, &[LIGHTNING_BOLT, REDIRECT_LIGHTNING])
}

fn cast_study(s: &GameState) -> GameState {
    let study = s.find_in_hand_named(P0, "Test Study").unwrap();
    resolve_top(&cast_from(s, P0, study, vec![], Payment::from_pool()).unwrap())
}

/// Rules 701.48 / 701.48a: learning, the player may discard a card; if they do, they
/// draw a card, and nothing comes from outside the game.
#[test]
fn learning_may_discard_to_draw() {
    let s = cast_study(&learning().hand(P0, &[FOREST]).build());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.pending.is_none(), "no Lesson after discarding");
    assert_eq!(s.player(P0).sideboard.len(), 2);
}

/// Rules 701.48a / 400.11b / 205.3k: a player who didn't discard may put a
/// Lesson card they own from outside the game into their hand; only
/// Lessons are offered.
#[test]
fn learning_without_discarding_may_fetch_a_lesson() {
    let s = cast_study(&learning().hand(P0, &[FOREST]).build());
    let s = choose(&s, P0, vec![]);
    match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::FromOutsideGame { candidates, .. },
            ..
        }) => assert_eq!(candidates, &vec![1], "only the Lesson"),
        other => panic!("expected a Lesson choice, got {other:?}"),
    }
    let s = option(&s, P0, 0);
    assert!(s.find_in_hand(P0, &REDIRECT_LIGHTNING).is_some());
    assert!(s.find_in_hand(P0, &ISLAND).is_none(), "nothing drawn");
    assert_eq!(s.player(P0).sideboard.len(), 1);
}

/// Rule 701.48a: with no card to discard, the player may still fetch a
/// Lesson, or take nothing (400.11b).
#[test]
fn learning_with_an_empty_hand_may_take_nothing() {
    let s = cast_study(&learning().build());
    let s = option(&s, P0, 1);
    assert!(s.player(P0).hand.is_empty());
    assert_eq!(s.player(P0).sideboard.len(), 2);
}

/// "As this land enters, you may reveal an Island or Mountain card from
/// your hand. If you don't, this land enters tapped."
fn test_snarl() -> CardDefinition {
    CardDefinition::land(OracleId::new("test-snarl"), "Test Snarl").with_ability(Ability::Static(
        StaticAbility::reveal_from_hand_or_enters_tapped(
            ObjectFilter::card_in_hand()
                .subtype("Island")
                .subtype("Mountain"),
        ),
    ))
}

fn play_test_snarl(s: &GameState) -> GameState {
    let land = s.find_in_hand_named(P0, "Test Snarl").unwrap();
    apply(
        s,
        GameAction::play_land(P0, land).build(),
        &ApplyFlags::NONE,
    )
    .unwrap()
}

fn test_snarl_land(s: &GameState) -> ObjectId {
    s.permanents()
        .find(|o| o.card.name == "Test Snarl")
        .map(|o| o.id)
        .or(match &s.pending {
            Some(Decision::EnterChoice { object, .. }) => Some(*object),
            _ => None,
        })
        .unwrap()
}

/// Rules 614.12 / 701.20a: revealing a matching card from the hand keeps
/// the land untapped; declining, it enters tapped.
#[test]
fn reveal_from_hand_or_enter_tapped() {
    let s = Scenario::new()
        .card_in_hand(P0, test_snarl())
        .hand(P0, &[MOUNTAIN])
        .build();
    let s = play_test_snarl(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EnterChoice {
            kind: EnterChoiceKind::BeholdOrEnterTapped,
            ..
        })
    ));
    let land = test_snarl_land(&s);
    let revealed = option(&s, P0, 1);
    assert!(!revealed.object(land).unwrap().tapped);
    assert!(
        revealed.find_in_hand(P0, &MOUNTAIN).is_some(),
        "revealed, kept"
    );
    let declined = option(&s, P0, 0);
    assert!(declined.object(land).unwrap().tapped);
}

/// Rule 701.20a: only a card in the hand can be revealed; a matching
/// permanent doesn't count (unlike behold, 701.4a).
#[test]
fn reveal_from_hand_ignores_permanents() {
    let s = Scenario::new()
        .card_in_hand(P0, test_snarl())
        .battlefield(P0, &[ISLAND])
        .hand(P0, &[FOREST])
        .build();
    let s = play_test_snarl(&s);
    assert!(s.pending.is_none(), "nothing to reveal");
    let land = test_snarl_land(&s);
    assert!(s.object(land).unwrap().tapped);
}

/// "Reveal cards from the top of your library until you reveal a nonland
/// card. You may cast that card without paying its mana cost. Put all
/// revealed cards not cast this way on the bottom of your library in a
/// random order."
fn test_chaos() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-chaos"), "Test Chaos", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{0}").unwrap())],
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("revealed"),
                Effect::may_cast(Objects::named("revealed"), true),
                Effect::PutIntoLibrary {
                    what: Objects::named("all revealed"),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        ),
    )
}

fn chaos(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .permanent(P0, test_chaos())
        .library(P0, library)
        .build();
    let chaos = s.find_on_battlefield_named(P0, "Test Chaos").unwrap();
    resolve_top(&activate(&s, P0, chaos, 0, vec![], Payment::from_pool()).unwrap())
}

/// Rules 701.20a / 608.2c: with every revealed card staying where it is,
/// "all revealed cards" are the ones turned over; declining the cast, the
/// match goes to the bottom with the others, below the unrevealed cards.
#[test]
fn reveal_until_then_all_revealed_cards_not_cast_go_to_the_bottom() {
    let s = chaos(&[FOREST, ISLAND, DIVINATION, SWAMP]);
    let s = option(&s, P0, 0);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names[0], "Swamp", "the unrevealed card is on top");
    let mut bottom = names[1..].to_vec();
    bottom.sort();
    assert_eq!(bottom, ["Divination", "Forest", "Island"]);
}

/// Casting the match, only the other revealed cards go to the bottom.
#[test]
fn reveal_until_cast_the_match_and_bottom_the_rest() {
    let s = chaos(&[FOREST, DIVINATION, SWAMP, ISLAND, PLAINS]);
    let divination = s.player(P0).library[1];
    let s = cast_from(
        &s,
        P0,
        divination,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::WithoutPayingManaCost),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = advance_until(&s, |s| s.stack.is_empty() && s.pending.is_none());
    // Divination drew Swamp and Island; Forest is at the bottom.
    assert_eq!(s.player(P0).hand.len(), 2);
    let names: Vec<String> = s
        .player(P0)
        .library
        .iter()
        .map(|id| s.object(*id).unwrap().card.name.clone())
        .collect();
    assert_eq!(names, ["Plains", "Forest"]);
}

/// Rules 701.47 / 701.47a / 701.47d: "amass Zombies N" with no Army creates a 0/0 black Zombie
/// Army token and puts the counters on it.
#[test]
fn amass_zombies_creates_a_zombie_army() {
    let spell = CardDefinition::sorcery(OracleId::new("test-amass-z"), "Test Amass", "{0}")
        .spell(vec![], Effect::amass_you("Zombie", 2));
    let s = Scenario::new().card_in_hand(P0, spell).build();
    let card = s.find_in_hand_named(P0, "Test Amass").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let army = s
        .find_on_battlefield_named(P0, "Zombie Army Token")
        .unwrap();
    assert!(s.object(army).unwrap().card.is_token);
    assert_eq!((s.power(army), s.toughness(army)), (Some(2), Some(2)));
    assert_eq!(s.characteristics(army).unwrap().colors, vec![Color::Black]);
}

/// Rule 701.10d: doubling a life total of less than 0 makes the player lose
/// life (Beacon of Immortality's ruling: -10 becomes -20), a life loss that
/// "whenever you lose life" sees.
#[test]
fn doubling_a_negative_life_total_loses_life() {
    let beacon = CardDefinition::instant(OracleId::new("test-beacon"), "Test Beacon", "{0}").spell(
        vec![TargetSpec::player()],
        Effect::double_life(PlayerRef::Target(0)),
    );
    let angel = CardDefinition::artifact(OracleId::new("test-angel"), "Test Angel", "{0}")
        .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win()))
        .with_ability(Ability::triggered(
            Trigger::loses_life(Who::You),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ));
    let s = Scenario::new()
        .life(P1, -10)
        .permanent(P1, angel)
        .library(P1, &[FOREST])
        .card_in_hand(P0, beacon)
        .build();
    let card = s.find_in_hand_named(P0, "Test Beacon").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, -20);
    assert_eq!(s.stack.len(), 1, "the life loss triggers");
    // A life total of 0 stays 0.
    let s = Scenario::new()
        .life(P1, 0)
        .permanent(
            P1,
            CardDefinition::artifact(OracleId::new("test-plate"), "Test Plate", "{0}")
                .with_ability(Ability::Static(StaticAbility::cant_lose_nor_opponents_win())),
        )
        .card_in_hand(
            P0,
            CardDefinition::instant(OracleId::new("test-beacon"), "Test Beacon", "{0}").spell(
                vec![TargetSpec::player()],
                Effect::double_life(PlayerRef::Target(0)),
            ),
        )
        .build();
    let card = s.find_in_hand_named(P0, "Test Beacon").unwrap();
    let s = resolve_top(
        &cast_from(&s, P0, card, vec![Target::Player(P1)], Payment::default()).unwrap(),
    );
    assert_eq!(s.player(P1).life, 0);
}

/// Rules 701.25a / 613.11: "you may look at an additional two cards each
/// time you surveil": surveil 1 looks at three cards, two such permanents
/// at five; the opponent's surveil is unchanged. Surveil is still the
/// original number (the surveil 1 is what triggers and is counted).
#[test]
fn rule_701_25a_looking_at_additional_cards_when_surveilling() {
    let extra = || {
        CardDefinition::enchantment(OracleId::new("test-extra-surveil"), "Extra Surveil", "{1}")
            .with_ability(Ability::Static(StaticAbility::surveil_looks_at_additional(
                2,
            )))
    };
    let spell = |p: &str| {
        CardDefinition::instant(
            OracleId::new(format!("test-surveil-1-{p}")),
            "Surveil 1",
            "{0}",
        )
        .spell(vec![], Effect::surveil(1))
    };
    let looked = |s: &GameState| {
        let Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { looked },
            ..
        }) = s.pending.clone()
        else {
            panic!("expected a surveil, got {:?}", s.pending);
        };
        looked.len()
    };
    let library = [SWAMP, ISLAND, MOUNTAIN, FOREST, PLAINS, SWAMP, ISLAND];
    let s = Scenario::new()
        .permanent(P0, extra())
        .card_in_hand(P0, spell("a"))
        .library(P0, &library)
        .build();
    let card = s.find_in_hand_named(P0, "Surveil 1").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(looked(&s), 3);
    let s = Scenario::new()
        .permanent(P0, extra())
        .permanent(P0, extra())
        .card_in_hand(P0, spell("b"))
        .library(P0, &library)
        .build();
    let card = s.find_in_hand_named(P0, "Surveil 1").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(looked(&s), 5);
    let s = Scenario::new()
        .permanent(P1, extra())
        .card_in_hand(P0, spell("c"))
        .library(P0, &library)
        .build();
    let card = s.find_in_hand_named(P0, "Surveil 1").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    assert_eq!(looked(&s), 1);
}

/// Rule 705.2: "flip a coin until you lose a flip; for each flip you won,
/// ...": `LastCount` is the flips won, which varies with the coin (705.1);
/// with the first flip fixed (705.3) at least one is won.
#[test]
fn rule_705_2_flipping_until_you_lose_a_flip() {
    let streak = CardDefinition::sorcery(OracleId::new("test-streak"), "Test Streak", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::flip_coins_until_lost(PlayerRef::Controller).named("wins"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("wins"),
            },
        ]),
    );
    let won = |seed: u64, fixed: bool| {
        let mut b = Scenario::new().seed(seed).card_in_hand(P0, streak.clone());
        if fixed {
            b = b.permanent(P0, two_headed());
        }
        let s = b.build();
        let card = s.find_in_hand_named(P0, "Test Streak").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        s.player(P0).life - 20
    };
    let free: Vec<i32> = (0..20).map(|seed| won(seed, false)).collect();
    assert!(
        free.contains(&0) && free.iter().any(|n| *n >= 1),
        "{free:?}"
    );
    assert!((0..20).all(|seed| won(seed, true) >= 1));
}

/// Rules 705.3 / 104.4b: when every flip is won, "flip a coin until you
/// lose a flip" never ends: a loop of mandatory actions, and the game is
/// a draw.
#[test]
fn rule_104_4b_flipping_until_you_lose_with_every_flip_won_is_a_draw() {
    let always = CardDefinition::enchantment(OracleId::new("test-always"), "Always Heads", "{0}")
        .with_ability(Ability::Static(StaticAbility::CoinsComeUpHeads {
            who: Who::You,
        }));
    let streak = CardDefinition::sorcery(OracleId::new("test-streak"), "Test Streak", "{0}")
        .spell(vec![], Effect::flip_coins_until_lost(PlayerRef::Controller));
    let s = Scenario::new()
        .permanent(P0, always)
        .card_in_hand(P0, streak)
        .build();
    let card = s.find_in_hand_named(P0, "Test Streak").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.status, GameStatus::Finished { winner: None });
}

/// Rules 705.2 / 608.2c: "flip a coin for each creature ... destroy each
/// creature whose coin comes up tails": one coin per object, the tails ones
/// `Objects::Tracked`, destroyed together; with the coins fixed heads
/// (705.3) none is.
#[test]
fn rule_705_2_a_coin_for_each_object() {
    let bear = |n: usize| {
        CardDefinition::creature(
            OracleId::new(format!("test-bear-{n}")),
            "Bear",
            "{0}",
            &["Bear"],
            2,
            2,
        )
    };
    let culling = CardDefinition::sorcery(OracleId::new("test-culling"), "Test Culling", "{0}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::flip_coin_for_each(Objects::Matching(ObjectFilter::creature()))
                    .named("wins"),
                Effect::Destroy(Objects::named("wins")),
            ]),
        );
    let survivors = |seed: u64, fixed: bool| {
        let mut b = Scenario::new().seed(seed).card_in_hand(P0, culling.clone());
        for n in 0..6 {
            b = b.permanent(if n % 2 == 0 { P0 } else { P1 }, bear(n));
        }
        if fixed {
            b = b.permanent(P0, two_headed());
        }
        let s = b.build();
        let card = s.find_in_hand_named(P0, "Test Culling").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        s.permanents().filter(|o| o.card.name == "Bear").count()
    };
    let counts: Vec<usize> = (0..10).map(|seed| survivors(seed, false)).collect();
    assert!(counts.iter().all(|n| *n < 6), "{counts:?}");
    assert!(counts.iter().any(|n| *n > 0), "{counts:?}");
    assert_eq!(survivors(0, true), 6);
}

/// Rules 705.2 / 705.3: "whenever you win a coin flip" and "whenever you
/// lose a coin flip" trigger on each called flip by its result; "flip N
/// coins" (nobody calls them) triggers neither.
#[test]
fn rule_705_2_won_and_lost_flips_trigger_by_their_result() {
    let gamble = CardDefinition::sorcery(OracleId::new("test-gamble"), "Test Gamble", "{0}")
        .spell(vec![], Effect::flip_coin(None, None));
    let toss = CardDefinition::sorcery(OracleId::new("test-toss"), "Test Toss", "{0}")
        .spell(vec![], Effect::flip_coins(3));
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::won_flip(Who::You, true)),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Whenever you win a coin flip, you gain 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::won_flip(Who::You, false)),
                vec![],
                Effect::gain_life(10),
            )
            .with_text("Whenever you lose a coin flip, you gain 10 life."),
        );
    let (mut won, mut lost) = (0, 0);
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, gamble.clone())
            .card_in_hand(P0, toss.clone())
            .build();
        let card = s.find_in_hand_named(P0, "Test Gamble").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.stack.len(), 1, "one trigger, won or lost");
        let s = resolve_top(&s);
        match s.player(P0).life {
            21 => won += 1,
            30 => lost += 1,
            l => panic!("life {l}"),
        }
        let card = s.find_in_hand_named(P0, "Test Toss").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
        assert!(
            s.stack.is_empty(),
            "uncalled coins are neither won nor lost"
        );
    }
    assert!(won > 0 && lost > 0, "won {won}, lost {lost}");
}

/// Rules 614.1a / 701.9a / 122.6a (Dodecapod: "if a spell or ability an
/// opponent controls causes you to discard this card, put it onto the
/// battlefield with two +1/+1 counters on it instead of putting it into
/// your graveyard"): a discard replacement whose instead is an effect is
/// followed with the card as "this": it enters with the counters, and it
/// was still discarded ("whenever a player discards a card" triggers, with
/// the permanent as the discarded card). A discard of your own causing
/// isn't replaced.
#[test]
fn rule_614_1a_a_discard_replaced_by_entering_with_counters() {
    let pod = || {
        CardDefinition::creature(
            OracleId::new("test-pod"),
            "Test Pod",
            "{4}",
            &["Golem"],
            3,
            3,
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Discarded {
                what: ObjectFilter::attached_self(),
                by_opponent: true,
            },
            instead: Instead::Effect(Box::new(
                Effect::put_onto_battlefield(Objects::This)
                    .with_entry_counters(CounterKind::PlusOnePlusOne, Amount::Fixed(2)),
            )),
        }))
    };
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Test Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Discarded)),
            vec![],
            Effect::gain_life(1),
        ));
    let discard = || {
        CardDefinition::sorcery(OracleId::new("test-discard"), "Test Discard", "{0}").spell(
            vec![TargetSpec::player()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(1)),
            },
        )
    };
    let cast_at = |caster: PlayerId| {
        let s = Scenario::new()
            .active_player(caster)
            .card_in_hand(caster, discard())
            .permanent(P0, watcher.clone())
            .card_in_hand(P1, pod())
            .build();
        let spell = s.find_in_hand_named(caster, "Test Discard").unwrap();
        let s = resolve_top(
            &apply(
                &s,
                GameAction::cast(caster, spell)
                    .targets(vec![Target::Player(P1)])
                    .payment(Payment::from_pool())
                    .build(),
                &ApplyFlags::NONE,
            )
            .unwrap(),
        );
        // The watcher's trigger.
        resolve_top(&s)
    };
    let s = cast_at(P0);
    let pod = s
        .find_on_battlefield_named(P1, "Test Pod")
        .expect("put onto the battlefield");
    assert_eq!(
        s.object(pod)
            .unwrap()
            .counters
            .get(&CounterKind::PlusOnePlusOne),
        Some(&2)
    );
    assert_eq!(s.power(pod), Some(5));
    assert_eq!(s.player(P0).life, 21, "it was discarded");
    let s = cast_at(P1);
    assert!(
        s.find_in_graveyard_named(P1, "Test Pod").is_some(),
        "not an opponent's"
    );
}

/// Rules 608.2d / 701.21a: "sacrifice any number of permanents" offers only
/// those that can be sacrificed.
#[test]
fn sacrificing_any_number_offers_only_what_can_be_sacrificed() {
    let sacrifice_many = CardDefinition::instant(
        OracleId::new("test-sacrifice-many"),
        "Test Sacrifice Many",
        "{0}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().you_control(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")),
        ]),
    );
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, FOREST])
        .permanent(P0, sacrifice_warden())
        .card_in_hand(P0, sacrifice_many)
        .build();
    let forest = s.find_on_battlefield(P0, &FOREST).unwrap();
    let spell = s.find_in_hand_named(P0, "Test Sacrifice Many").unwrap();
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    let Some(Decision::EffectChoice {
        choice: EffectChoice::ChooseObjects { candidates, .. },
        ..
    }) = &s.pending
    else {
        panic!("which to sacrifice: {:?}", s.pending);
    };
    assert_eq!(candidates, &vec![forest]);
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_on_battlefield(P0, &FOREST).is_none());
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_some());
}

/// Rule 608.2d: "choose a permanent of each permanent type": one with several
/// types may be chosen for any of them, or for all.
#[test]
fn a_permanent_of_each_type_may_be_two_where_one_has_both() {
    let spare = CardDefinition::instant(OracleId::new("test-spare"), "Test Spare", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: true,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::Matching(
                ObjectFilter::permanent()
                    .you_control()
                    .other_than(Objects::named("chosen")),
            )),
        ]),
    );
    let golem = CardDefinition::creature(OracleId::new("golem"), "Golem", "{3}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact);
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, HILL_GIANT, FOREST])
        .permanent(P0, golem)
        .card_in_hand(P0, spare)
        .build();
    let of = |id: &OracleId| s.find_on_battlefield(P0, id).unwrap();
    let (bear, giant, forest) = (of(&BEAR_CUB), of(&HILL_GIANT), of(&FOREST));
    let golem = of(&OracleId::new("golem"));
    let spell = s.find_in_hand_named(P0, "Test Spare").unwrap();
    let s = resolve_top(&cast_from(&s, P0, spell, vec![], Payment::default()).unwrap());
    let chosen = |objects: Vec<ObjectId>| {
        let player = P0;
        let choice = GameAction::ChooseObjects { player, objects };
        apply(&s, choice, &ApplyFlags::NONE)
    };
    let left = |objects: Vec<ObjectId>| chosen(objects).unwrap().permanents_controlled_by(P0);
    assert_eq!(left(vec![golem, forest]), vec![forest, golem], "as both");
    assert_eq!(
        left(vec![golem, bear, forest]),
        vec![bear, forest, golem],
        "as the artifact"
    );
    assert!(chosen(vec![golem, bear, giant, forest]).is_err());
    assert!(chosen(vec![bear, giant, forest]).is_err());
    assert!(chosen(vec![bear, forest]).is_err(), "there is an artifact");
    assert!(chosen(vec![golem]).is_err(), "there is a land");
}

/// Rules 614.1a / 701.44a / 701.50a: "if a creature you control would
/// explore, instead it explores, then it explores again"; the same for
/// connive. The second is a whole action of its own: its choices are made
/// after the first's.
#[test]
fn exploring_and_conniving_twice_instead() {
    let tracker = |event| {
        CardDefinition::enchantment(OracleId::new("test-tracker"), "Test Tracker", "{0}")
            .with_ability(Ability::Static(StaticAbility::Replace {
                event,
                instead: Instead::Double,
            }))
    };
    let mine = || ObjectFilter::creature().you_control();
    let s = Scenario::new()
        .permanent(P0, tracker(ProposedEvent::Explore { what: mine() }))
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(
            P0,
            connive_spell("Scout", Effect::explores(Objects::Target(0))),
        )
        .library(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("Scout"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.power(bear), Some(3), "the first, a nonland card");
    let top = s.player(P0).library[0];
    let s = choose(&s, P0, vec![top]);
    assert!(s.pending.is_none());
    assert!(s.find_in_hand(P0, &FOREST).is_some(), "the second, a land");
    assert_eq!(s.power(bear), Some(3));

    let s = Scenario::new()
        .permanent(
            P0,
            tracker(ProposedEvent::Connive {
                what: ObjectFilter::creature().you_control(),
            }),
        )
        .battlefield(P0, &[BEAR_CUB])
        .card_in_hand(
            P0,
            connive_spell("Test Connive", Effect::connive_objects(Objects::Target(0))),
        )
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[HILL_GIANT, FOREST])
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("Test Connive"),
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    let giant = s.find_in_hand(P0, &HILL_GIANT).expect("drew for the first");
    assert!(s.find_in_hand(P0, &FOREST).is_none(), "not the second yet");
    let s = choose(&s, P0, vec![giant]);
    assert_eq!(s.power(bear), Some(3));
    let forest = s.find_in_hand(P0, &FOREST).expect("drew for the second");
    let s = choose(&s, P0, vec![forest]);
    assert_eq!(s.power(bear), Some(3), "a land discarded");
    assert!(s.pending.is_none() && s.stack.is_empty());
}

/// Rule 701.25a: "cards in your graveyard you've surveilled this turn": put
/// there by surveilling, not by milling, and not the ones kept.
#[test]
fn cards_surveilled_this_turn() {
    let surveilled = ObjectFilter::card_in_graveyard()
        .you_own()
        .events_this_turn(
            EventFilter::new(EventKind::ZoneChange)
                .by(Who::You)
                .with(EventPredicate::BySurveil),
            EventRole::Object,
        );
    let spell = CardDefinition::sorcery(OracleId::new("test-eye"), "Test Eye", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
            Effect::surveil(2),
            Effect::ReturnToHand(Objects::Matching(surveilled)),
        ]),
    );
    let s = Scenario::new()
        .card_in_hand(P0, spell)
        .library(P0, &[HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &OracleId::new("test-eye"),
        vec![],
        Payment::default(),
    ));
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = choose(&s, P0, vec![bears]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P0, &HILL_GIANT).is_some(), "milled");
    assert_eq!(s.player(P0).library.len(), 1, "the Forest was kept");
}

/// Rules 614.1a / 701.22: "if you would scry a number of cards, scry that
/// many cards plus one instead"; scrying 0 is no event (701.22b), and the
/// opponent's scrying isn't yours.
#[test]
fn a_scry_can_be_that_many_plus_one() {
    let plus_one = CardDefinition::enchantment(OracleId::new("plus-one"), "Plus One", "{0}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Scry { who: Who::You },
            instead: Instead::Plus(Amount::Fixed(1)),
        }));
    let looked = |controller: PlayerId, n: i32| {
        let s = Scenario::new()
            .permanent(controller, plus_one.clone())
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("scry"), "Scry", "{0}")
                    .spell(vec![], Effect::Scry(Amount::Fixed(n))),
            )
            .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &OracleId::new("scry"),
            vec![],
            Payment::default(),
        ));
        match &s.pending {
            Some(Decision::EffectChoice {
                choice: EffectChoice::Scry { looked },
                ..
            }) => looked.len(),
            _ => 0,
        }
    };
    assert_eq!(looked(P0, 2), 3);
    assert_eq!(looked(P0, 0), 0);
    assert_eq!(looked(P1, 2), 2);
}

/// Rules 701.22a / 701.22d: "whenever you scry, ... where X is the number of
/// cards looked at while scrying this way" counts the cards looked at, not
/// the ones put on the bottom, and not N when the library is smaller.
#[test]
fn a_scry_trigger_knows_how_many_cards_were_looked_at() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::scries(Who::You),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ));
    let look = CardDefinition::sorcery(OracleId::new("test-look"), "Look", "{0}")
        .spell(vec![], Effect::Scry(Amount::Fixed(3)));
    for (library, looked_at) in [
        (vec![FOREST, ISLAND, MOUNTAIN, PLAINS], 3),
        (vec![FOREST, ISLAND], 2),
    ] {
        let s = Scenario::new()
            .permanent(P0, watcher.clone())
            .card_in_hand(P0, look.clone())
            .library(P0, &library)
            .build();
        let id = s.find_in_hand_named(P0, "Look").unwrap();
        let s = resolve_top(&cast_from(&s, P0, id, vec![], Payment::default()).unwrap());
        let top = s.player(P0).library[0];
        let s = resolve_top(&choose(&s, P0, vec![top]));
        assert_eq!(s.player(P0).life, 20 + looked_at);
    }
}

/// Rules 701.17a / 603.2c: "whenever a player mills one or more creature
/// cards": once for each player's mill, however many it milled, and also
/// where a replacement put them (701.17c); not for a mill of other cards,
/// nor for cards put into a graveyard any other way.
#[test]
fn rule_701_17a_whenever_a_player_mills_creature_cards() {
    let watcher = CardDefinition::enchantment(OracleId::new("test-watch"), "Watcher", "{0}")
        .with_ability(Ability::triggered(
            Trigger::On(EventFilter::mills_one_or_more(
                Who::Any,
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            )),
            vec![],
            Effect::gain_life(1),
        ));
    let sorcery = |name: &str, id: &'static str, e| {
        CardDefinition::sorcery(OracleId::new(id), name, "{0}").spell(vec![], e)
    };
    let mill = |player, n| Effect::Mill {
        player,
        count: Amount::Fixed(n),
    };
    let base = Scenario::new()
        .permanent(P0, watcher)
        .card_in_hand(
            P0,
            sorcery("Both", "test-both", mill(PlayerRef::EachPlayer, 2)),
        )
        .card_in_hand(
            P0,
            sorcery("One", "test-one", mill(PlayerRef::Controller, 1)),
        )
        .card_in_hand(
            P0,
            sorcery("Surveil", "test-surveil", Effect::Surveil(Amount::Fixed(1))),
        );
    let go = |s: &GameState, name: &str| {
        let card = s.find_in_hand_named(P0, name).unwrap();
        resolve_top(&cast_from(s, P0, card, vec![], Payment::from_pool()).unwrap())
    };
    let s = base
        .library(P0, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
        .library(P1, &[FOREST, BEAR_CUB, FOREST])
        .build();
    let both = go(&s, "Both");
    assert_eq!(both.stack.len(), 2, "once for each player");
    assert_eq!(resolve_stack(&both).player(P0).life, 22);
    let land = go(&resolve_stack(&both), "One");
    assert!(land.stack.is_empty(), "a land card");
    // Surveil isn't milling.
    let top = s.player(P0).library[0];
    let s2 = choose(&go(&s, "Surveil"), P0, vec![top]);
    assert!(s2.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(s2.player(P0).graveyard.len(), 2, "the sorcery and the card");
    assert!(s2.stack.is_empty());
    // Exiled instead, still milled.
    let rip = Scenario::new().battlefield(P0, &[REST_IN_PEACE]).add_to(&s);
    assert_eq!(resolve_stack(&go(&rip, "Both")).player(P0).life, 22);
}

/// Rule 701.44d: when several permanents of a player are to explore, that
/// player chooses which explores next, seeing what the ones before found.
#[test]
fn rule_701_44d_a_player_chooses_which_explores_next() {
    let scout = |name: &str| CardDefinition::creature(OracleId::new(name), name, "{0}", &[], 1, 1);
    let march = CardDefinition::sorcery(OracleId::new("test-march"), "March", "{0}").spell(
        vec![],
        Effect::explores(Objects::Matching(ObjectFilter::creature().you_control())),
    );
    let s = Scenario::new()
        .permanent(P0, scout("One"))
        .permanent(P0, scout("Two"))
        .permanent(P0, scout("Three"))
        .library(P0, &[BEAR_CUB, FOREST, FOREST])
        .card_in_hand(P0, march)
        .build();
    let [one, two, three] =
        ["One", "Two", "Three"].map(|n| s.find_on_battlefield_named(P0, n).unwrap());
    let card = s.find_in_hand_named(P0, "March").unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
    let next = |s: &GameState| match &s.pending {
        Some(Decision::EffectChoice {
            player: P0,
            choice: EffectChoice::ChooseObjects { candidates, .. },
        }) => candidates.clone(),
        other => panic!("expected which explores next, got {other:?}"),
    };
    assert_eq!(next(&s), vec![one, two, three]);
    let refused = GameAction::ChooseObjects {
        player: P0,
        objects: vec![],
    };
    assert!(apply(&s, refused, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![two]);
    // The Bear Cub: a counter on Two, and it goes to the graveyard.
    let s = choose(&s, P0, vec![s.player(P0).library[0]]);
    assert_eq!(next(&s), vec![one, three]);
    let s = choose(&s, P0, vec![three]);
    // The last one isn't asked about.
    assert!(s.pending.is_none());
    let counters = |id| s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne);
    assert_eq!([one, two, three].map(counters), [0, 1, 0]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

/// Rules 614.1a / 701.22b: "if you would scry a number of cards, draw that
/// many cards instead": nobody scries, so "whenever you scry" doesn't
/// trigger, and with another replacement the player affected may have it
/// scry one more first (616.1), then draw them all.
#[test]
fn a_scry_can_be_replaced_with_drawing_that_many() {
    let replacing = |id: &str, instead: Instead| {
        CardDefinition::enchantment(OracleId::new(id), id, "{0}").with_ability(Ability::Static(
            StaticAbility::Replace {
                event: ProposedEvent::Scry { who: Who::You },
                instead,
            },
        ))
    };
    let draw = replacing(
        "draw",
        Instead::Effect(Box::new(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::EventAmount,
        })),
    )
    .with_ability(Ability::triggered(
        Trigger::On(EventFilter::new(EventKind::Scried).by(Who::You)),
        vec![],
        Effect::gain_life(5),
    ));
    let plus_one = replacing("plus", Instead::Plus(Amount::Fixed(1)));
    let after = |n: i32, others: Vec<CardDefinition>| {
        let mut s = Scenario::new();
        for other in others {
            s = s.permanent(P0, other);
        }
        let s = s
            .card_in_hand(
                P0,
                CardDefinition::sorcery(OracleId::new("scry"), "Scry", "{0}")
                    .spell(vec![], Effect::Scry(Amount::Fixed(n))),
            )
            .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
            .build();
        let card = s.find_in_hand_named(P0, "Scry").unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::default()).unwrap());
        (s.player(P0).hand.len(), s.stack.len(), s.pending.is_some())
    };
    assert_eq!(after(2, vec![draw.clone()]), (2, 0, false));
    assert_eq!(after(0, vec![draw.clone()]), (0, 0, false));
    // In timestamp order: one more, then all three drawn.
    assert_eq!(after(2, vec![plus_one, draw]), (3, 0, false));
}
