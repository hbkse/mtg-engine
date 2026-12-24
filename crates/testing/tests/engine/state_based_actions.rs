//! State-based actions (rule 704): checked whenever a player would receive
//! priority, all applicable ones performed at once, repeated until none
//! apply.

use crate::cards::ids::*;
use crate::common::*;
use mtg_engine::*;

#[test]
fn plus_and_minus_counters_annihilate() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 3)
        .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 1)
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Rule 704.5q: checked the next time a player would receive priority.
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let obj = s.object(bear).unwrap();
    assert_eq!(obj.counter(&CounterKind::PlusOnePlusOne), 2);
    assert_eq!(obj.counter(&CounterKind::MinusOneMinusOne), 0);
    assert_eq!(s.toughness(bear), Some(4));
}

/// A creature that gains 1 life for its controller whenever a +1/+1
/// counter is removed from it, and can't have more than `max` +1/+1
/// counters (when given).
fn counter_watcher(max: Option<u32>) -> CardDefinition {
    let mut card = CardDefinition::creature(
        OracleId::new("test-counter-watcher"),
        "Test Watcher",
        "{2}",
        &["Hydra"],
        0,
        3,
    )
    .with_ability(Ability::triggered(
        Trigger::a_counter_removed(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne),
        vec![],
        Effect::gain_life(1),
    ));
    if let Some(max) = max {
        card = card.with_ability(Ability::Static(StaticAbility::MaxCounters {
            counter: CounterKind::PlusOnePlusOne,
            max,
        }));
    }
    card
}

/// Rules 704.5q / 122.3: annihilation removes N +1/+1 and N -1/-1 counters,
/// and those are counters removed: "whenever a +1/+1 counter is removed"
/// triggers for each (Protean Hydra's ruling).
#[test]
fn annihilated_counters_are_removed_counters() {
    let card = counter_watcher(None);
    let id = card.oracle_id.clone().unwrap();
    let s = Scenario::new()
        .permanent(P0, card)
        .counters(P0, &id, CounterKind::PlusOnePlusOne, 3)
        .counters(P0, &id, CounterKind::MinusOneMinusOne, 2)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let w = s.find_on_battlefield_named(P0, "Test Watcher").unwrap();
    assert_eq!(
        s.object(w).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        s.stack.len(),
        2,
        "one trigger for each +1/+1 counter removed"
    );
}

/// Rule 704.5r: a permanent that can't have more than N counters of a kind
/// has all but N removed, and those are counters removed (122.1).
#[test]
fn counters_over_the_maximum_are_removed_counters() {
    let card = counter_watcher(Some(1));
    let id = card.oracle_id.clone().unwrap();
    let s = Scenario::new()
        .permanent(P0, card)
        .counters(P0, &id, CounterKind::PlusOnePlusOne, 3)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    let w = s.find_on_battlefield_named(P0, "Test Watcher").unwrap();
    assert_eq!(
        s.object(w).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(s.stack.len(), 2, "one trigger for each counter removed");
}

#[test]
fn zero_toughness_goes_to_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 2)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
}

#[test]
fn state_based_actions_are_simultaneous() {
    // Rule 704.3: both players at 0 life lose at the same time, a draw
    // (104.4a), rather than whoever is checked first losing alone.
    let s = Scenario::new().life(P0, 0).life(P1, 0).build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert_eq!(s.status, GameStatus::Finished { winner: None });
}

#[test]
fn aura_on_a_creature_that_died_follows_on_the_next_check() {
    // The creature has 0 toughness (704.5f); its Aura is then attached to nothing
    // and goes to the graveyard (704.5m), in the repeated check (704.3).
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .attached(P0, &ANGELIC_DESTINY, P0, &BEAR_CUB)
        .counters(P0, &BEAR_CUB, CounterKind::MinusOneMinusOne, 6)
        .build();
    let s = apply(&s, GameAction::pass(P0), &ApplyFlags::NONE).unwrap();
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert!(s.find_in_graveyard(P0, &ANGELIC_DESTINY).is_some());
    assert_eq!(s.stack.len(), 1, "Angelic Destiny's dies trigger");
}

/// Rules 704.3 / 101.4 / 603.10a: the legend rule's choices are made first,
/// the active player's before the other's; then what they leave dies at the
/// same time as everything else the check does, so a creature dying with
/// them sees them all.
#[test]
fn rule_704_3_the_legend_rule_applies_with_the_rest_of_the_check() {
    let legend = || {
        CardDefinition::creature(OracleId::new("test-hero"), "Hero", "{0}", &["Elf"], 1, 9)
            .legendary()
    };
    let mourner = CardDefinition::creature(
        OracleId::new("test-mourner"),
        "Mourner",
        "{0}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a creature dies, you gain 1 life."),
    );
    let ping = CardDefinition::sorcery(OracleId::new("test-ping"), "Ping", "{0}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(1),
            },
        ]),
    );
    let s = Scenario::new()
        .active_player(P1)
        .permanent(P0, legend())
        .card_in_hand(P0, legend())
        .permanent(P1, legend())
        .card_in_hand(P1, legend())
        .permanent(P0, mourner)
        .card_in_hand(P1, ping)
        .build();
    let card = s.find_in_hand_named(P1, "Ping").unwrap();
    let mut s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::default()).unwrap());
    for chooser in [P1, P0] {
        let Some(Decision::LegendRule {
            player, candidates, ..
        }) = s.pending.clone()
        else {
            panic!("{:?}", s.pending)
        };
        assert_eq!((player, candidates.len()), (chooser, 2));
        assert_eq!(s.battlefield.len(), 5, "nothing has happened yet");
        s = choose(&s, chooser, vec![candidates[0]]);
    }
    assert!(s.pending.is_none(), "{:?}", s.pending);
    assert_eq!(s.battlefield.len(), 2);
    assert_eq!(resolve_stack(&s).player(P0).life, 23);
}

/// Rule 704.5g with "can't be destroyed by lethal damage unless lethal damage
/// dealt by a single source is marked on it": two sources' damage doesn't add
/// up, one source's does over several times, and a source with deathtouch
/// (704.5h) or 0 toughness (704.5f) isn't lethal damage.
#[test]
fn rule_704_5g_lethal_damage_only_from_one_source() {
    let enforcer = CardDefinition::creature(
        OracleId::new("test-enforcer"),
        "Enforcer",
        "{0}",
        &["Ogre"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::LethalDamageOnlyFromOneSource,
    }));
    let pinger =
        |name: &str| {
            CardDefinition::artifact(OracleId::new(name), name, "{0}").with_ability(
                Ability::activated(vec![], vec![TargetSpec::creature()], Effect::damage(2, 0)),
            )
        };
    let deadly = pinger("Deadly").with_keywords(&[Keyword::Deathtouch]);
    let s = Scenario::new()
        .permanent(P1, enforcer)
        .permanent(P0, pinger("One"))
        .permanent(P0, pinger("Two"))
        .permanent(P0, deadly)
        .build();
    let enforcer = s.find_on_battlefield_named(P1, "Enforcer").unwrap();
    let ping = |s: &GameState, name: &str| {
        let source = s.find_on_battlefield_named(P0, name).unwrap();
        let index = s
            .abilities_of(source)
            .iter()
            .position(|a| matches!(a, Ability::Activated(_)))
            .unwrap();
        let target = vec![Target::Object(enforcer)];
        resolve_top(&activate(s, P0, source, index, target, Payment::default()).unwrap())
    };
    let lives = |s: &GameState| s.find_on_battlefield_named(P1, "Enforcer").is_some();
    let one = ping(&s, "One");
    let both = ping(&one, "Two");
    assert_eq!(both.object(enforcer).unwrap().damage, 4);
    assert!(lives(&both), "2 damage from each of two sources");
    assert!(!lives(&ping(&both, "One")), "4 damage from one source");
    assert!(!lives(&ping(&one, "One")), "2 damage twice from one source");
    assert!(!lives(&ping(&s, "Deadly")), "deathtouch");
    // The next turn starts from no damage marked.
    let s = Scenario::new().add_to(&both);
    let next = advance_until(&s, |s| s.turn.active_player == P1);
    assert!(next.object(enforcer).unwrap().damage_by_source.is_empty());
}
