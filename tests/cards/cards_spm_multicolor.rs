//! Behaviour tests for the multicolored Marvel's Spider-Man (SPM) cards:
//! each test casts, activates, triggers or attacks with the card and checks
//! the result against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Scarlet Spider, Ben Reilly: "Web-slinging {R}{G}"; "If Scarlet Spider
/// was cast using web-slinging, he enters with X +1/+1 counters on him,
/// where X is the mana value of the returned creature" (Serra Angel: 5,
/// from last known information); cast normally, no counters.
#[test]
fn scarlet_spider_enters_with_the_returned_creatures_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST])
        .battlefield_tapped(P0, &[SERRA_ANGEL])
        .hand(P0, &[SCARLET_SPIDER_BEN_REILLY])
        .build();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let payment = Payment {
        additional: vec![AdditionalCost::Return(angel)],
        alternative: Some(AlternativeCost::WebSlinging),
        ..Payment::tap(&[
            s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
            s.find_on_battlefield(P0, &FOREST).unwrap(),
        ])
    };
    let slung = resolve_top(&cast(&s, P0, &SCARLET_SPIDER_BEN_REILLY, vec![], payment));
    let spider = slung
        .find_on_battlefield(P0, &SCARLET_SPIDER_BEN_REILLY)
        .unwrap();
    assert!(slung.find_in_hand(P0, &SERRA_ANGEL).is_some());
    assert_eq!(
        slung
            .object(spider)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        5
    );
    assert_eq!(slung.power(spider), Some(9));

    let lands = [
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
        s.find_all_on_battlefield(P0, &FOREST)[0],
        s.find_all_on_battlefield(P0, &FOREST)[1],
    ];
    let normal = resolve_top(&cast(
        &s,
        P0,
        &SCARLET_SPIDER_BEN_REILLY,
        vec![],
        Payment::tap(&lands),
    ));
    let spider = normal
        .find_on_battlefield(P0, &SCARLET_SPIDER_BEN_REILLY)
        .unwrap();
    assert_eq!(
        normal
            .object(spider)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Pumpkin Bombardment: "As an additional cost to cast this spell, discard
/// a card or pay {2}. Pumpkin Bombardment deals 3 damage to target
/// creature."
#[test]
fn pumpkin_bombardment_discards_or_pays_two() {
    let s = Scenario::new()
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[PUMPKIN_BOMBARDMENT, BEAR_CUB])
        .build();
    let swamps = s.find_all_on_battlefield(P0, &SWAMP);
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let cub = s.find_in_hand(P0, &BEAR_CUB).unwrap();
    let target = vec![Target::Object(angel)];
    let discarding = Payment {
        additional: vec![AdditionalCost::Discard(cub)],
        ..Payment::tap(&swamps[..1])
    };
    let d = resolve_top(&cast(
        &s,
        P0,
        &PUMPKIN_BOMBARDMENT,
        target.clone(),
        discarding,
    ));
    assert!(d.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(d.object(angel).unwrap().damage, 3);
    assert!(
        try_cast(
            &s,
            P0,
            &PUMPKIN_BOMBARDMENT,
            target.clone(),
            Payment::tap(&swamps[..1])
        )
        .is_err(),
        "neither discarded nor paid {{2}}"
    );
    let p = resolve_top(&cast(
        &s,
        P0,
        &PUMPKIN_BOMBARDMENT,
        target,
        Payment::tap(&swamps),
    ));
    assert!(p.find_in_hand(P0, &BEAR_CUB).is_some());
    assert_eq!(p.object(angel).unwrap().damage, 3);
}

fn counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn to_attack(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

fn to_combat_damage_triggers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        s.turn.step == Step::CombatDamage && !s.stack.is_empty()
    })
}

/// A vanilla 0-mana 1/1 creature with these subtypes.
fn test_creature(name: &str, subtypes: &[&str]) -> CardDefinition {
    CardDefinition::creature(
        OracleId::new(format!("test-{name}")),
        name,
        "{0}",
        subtypes,
        1,
        1,
    )
}

/// Araña, Heart of the Spider: "Whenever you attack, put a +1/+1 counter
/// on target attacking creature"; "Whenever a modified creature you control
/// deals combat damage to a player, exile the top card of your library. You
/// may play that card this turn": the Bear with the counter digs, Araña
/// (unmodified) doesn't.
#[test]
fn arana_counters_an_attacker_and_modified_creatures_dig() {
    let s = Scenario::new()
        .battlefield(P0, &[ARANA_HEART_OF_THE_SPIDER, BEAR_CUB])
        .library(P0, &[FOREST, ISLAND])
        .build();
    let arana = s
        .find_on_battlefield(P0, &ARANA_HEART_OF_THE_SPIDER)
        .unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = attack(&to_attack(&s), P0, &[arana, bear], P1);
    assert!(matches!(s.pending, Some(Decision::TriggerTargets { .. })));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(counters(&s, bear), 1);
    let s = to_combat_damage_triggers(&s);
    assert_eq!(s.stack.len(), 1, "only the modified Bear");
    let s = resolve_top(&s);
    let forest = exiled(&s, &FOREST);
    assert!(s.play_permissions.iter().any(|p| p.card == forest));
    assert_eq!(s.player(P1).life, 20 - 3 - 3);
}

/// Biorganic Carapace: entering, it attaches to target creature you
/// control (+2/+2); the creature's granted trigger draws a card for each
/// modified creature you control (the equipped Bear and the Lions with a
/// counter: two; the Elves aren't modified).
#[test]
fn biorganic_carapace_attaches_and_draws_per_modified_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS, LLANOWAR_ELVES])
        .counters(P0, &SAVANNAH_LIONS, CounterKind::PlusOnePlusOne, 1)
        .hand(P0, &[BIORGANIC_CARAPACE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .library(P0, &[FOREST, FOREST, FOREST])
        .build();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BIORGANIC_CARAPACE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!((s.power(bear), s.toughness(bear)), (Some(4), Some(4)));
    let s = attack(&to_attack(&s), P0, &[bear], P1);
    let s = to_combat_damage_triggers(&s);
    let hand = s.player(P0).hand.len();
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), hand + 2);
}

/// Carnage, Crimson Chaos: entering, it returns a creature card with mana
/// value 3 or less (not Serra Angel) that then attacks each combat and is
/// sacrificed when it deals combat damage to a player.
#[test]
fn carnage_returns_a_small_creature_that_must_attack_and_is_sacrificed() {
    let s = Scenario::new()
        .hand(P0, &[CARNAGE_CRIMSON_CHAOS])
        .graveyard(P0, &[BEAR_CUB, SERRA_ANGEL])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &CARNAGE_CRIMSON_CHAOS,
        vec![],
        Payment::from_pool(),
    ));
    let angel = s.find_in_graveyard(P0, &SERRA_ANGEL).unwrap();
    let bear = s.find_in_graveyard(P0, &BEAR_CUB).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(angel)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5"
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    // Its next turn: it must attack; it deals damage and is sacrificed.
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_attackers(P0, vec![]).build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "attacks each combat if able"
    );
    let s = attack(&s, P0, &[bear], P1);
    let s = resolve_top(&to_combat_damage_triggers(&s));
    assert!(s.find_on_battlefield(P0, &BEAR_CUB).is_none());
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    assert_eq!(s.player(P1).life, 18);
}

/// Carnage's mayhem {B}{R}: discarded this turn, it's cast from the
/// graveyard for {B}{R}.
#[test]
fn carnage_is_cast_with_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[SWAMP, MOUNTAIN])
        .hand(P0, &[CARNAGE_CRIMSON_CHAOS])
        .build();
    let card = s.find_in_hand(P0, &CARNAGE_CRIMSON_CHAOS).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &CARNAGE_CRIMSON_CHAOS).unwrap();
    let lands = [
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
        s.find_on_battlefield(P0, &MOUNTAIN).unwrap(),
    ];
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::tap(&lands)
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &CARNAGE_CRIMSON_CHAOS).is_some());
}

/// Cheering Crowd: at the beginning of each player's first main phase,
/// that player may put a +1/+1 counter on it and add {C} per counter: on
/// your turn you do; on the opponent's, the opponent chooses and gets the
/// mana; declining does nothing.
#[test]
fn cheering_crowd_gives_the_active_player_colorless_mana() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Draw)
        .battlefield(P0, &[CHEERING_CROWD])
        .unknown_library(P0, 5)
        .build();
    let crowd = s.find_on_battlefield(P0, &CHEERING_CROWD).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let yes = option(&s, P0, 1);
    assert_eq!(counters(&yes, crowd), 1);
    assert_eq!(yes.player(P0).mana_pool.get(ManaType::Colorless), 1);
    let no = option(&s, P0, 0);
    assert_eq!(counters(&no, crowd), 0);
    assert_eq!(no.player(P0).mana_pool.total(), 0);

    let s = Scenario::new()
        .turn(2)
        .active_player(P1)
        .step(Step::Draw)
        .battlefield(P0, &[CHEERING_CROWD])
        .counters(P0, &CHEERING_CROWD, CounterKind::PlusOnePlusOne, 1)
        .unknown_library(P1, 5)
        .build();
    let crowd = s.find_on_battlefield(P0, &CHEERING_CROWD).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    let Some(Decision::EffectChoice { player, .. }) = s.pending.clone() else {
        panic!("expected a choice, got {:?}", s.pending);
    };
    assert_eq!(player, P1, "that player chooses");
    let s = option(&s, P1, 1);
    assert_eq!(counters(&s, crowd), 2);
    assert_eq!(s.player(P1).mana_pool.get(ManaType::Colorless), 2);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Cosmic Spider-Man: at the beginning of combat on your turn, other
/// Spiders you control gain flying, first strike, trample, lifelink and
/// haste; a non-Spider doesn't.
#[test]
fn cosmic_spider_man_empowers_other_spiders() {
    let s = Scenario::new()
        .battlefield(P0, &[COSMIC_SPIDER_MAN, TREETOP_SNARESPINNER, BEAR_CUB])
        .build();
    let spider = s.find_on_battlefield(P0, &TREETOP_SNARESPINNER).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Trample,
        Keyword::Lifelink,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(spider, k), "{k:?}");
        assert!(!s.has_keyword(bear, k), "{k:?}");
    }
}

/// Doctor Octopus, Master Planner: other Villains get +2/+2; at your end
/// step with fewer than eight cards in hand, draw up to eight; with eight
/// or more, no trigger, and the maximum hand size is eight (nine cards:
/// discard one).
#[test]
fn doctor_octopus_fills_the_hand_to_eight() {
    let base = || {
        Scenario::new()
            .battlefield(
                P0,
                &[DOCTOR_OCTOPUS_MASTER_PLANNER, RED_ROOM_RECRUIT, BEAR_CUB],
            )
            .library(P0, &[FOREST; 10])
    };
    let s = base().hand(P0, &[ISLAND, ISLAND, ISLAND]).build();
    let recruit = s.find_on_battlefield(P0, &RED_ROOM_RECRUIT).unwrap();
    let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let doc = s
        .find_on_battlefield(P0, &DOCTOR_OCTOPUS_MASTER_PLANNER)
        .unwrap();
    assert_eq!(s.power(recruit), Some(3));
    assert_eq!(s.power(bear), Some(2));
    assert_eq!(s.power(doc), Some(4));
    let s = advance_until(&s, |s| s.turn.step == Step::End && !s.stack.is_empty());
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 8);

    let s = base().hand(P0, &[ISLAND; 9]).build();
    let s = advance_until(&s, |s| {
        s.turn.step == Step::End || matches!(s.pending, Some(Decision::Discard { .. }))
    });
    assert!(s.stack.is_empty(), "eight or more: no trigger");
    let s = advance_until(&s, |s| matches!(s.pending, Some(Decision::Discard { .. })));
    assert!(matches!(
        s.pending,
        Some(Decision::Discard { count: 1, .. })
    ));
}

/// Gallant Citizen: "When this creature enters, draw a card."
#[test]
fn gallant_citizen_draws_on_entering() {
    let s = Scenario::new()
        .hand(P0, &[GALLANT_CITIZEN])
        .battlefield(P0, &[FOREST, PLAINS])
        .library(P0, &[ISLAND])
        .build();
    let lands = [
        s.find_on_battlefield(P0, &FOREST).unwrap(),
        s.find_on_battlefield(P0, &PLAINS).unwrap(),
    ];
    let s = resolve_top(&cast(
        &s,
        P0,
        &GALLANT_CITIZEN,
        vec![],
        Payment::tap(&lands),
    ));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Green Goblin, Revenant: attacking, you discard a card, then draw one for
/// each card you've discarded this turn (two, with one discarded earlier).
#[test]
fn green_goblin_discards_then_draws_per_discard_this_turn() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .battlefield(P0, &[GREEN_GOBLIN_REVENANT])
        .hand(P0, &[FOREST, ISLAND, SWAMP])
        .library(P0, &[PLAINS, MOUNTAIN, PLAINS])
        .build();
    let goblin = s.find_on_battlefield(P0, &GREEN_GOBLIN_REVENANT).unwrap();
    let attacked = |s: &GameState| {
        let s = attack(&to_attack(s), P0, &[goblin], P1);
        resolve_top(&s)
    };
    // No earlier discard: one card.
    let once = attacked(&s);
    let island = once.find_in_hand(P0, &ISLAND).unwrap();
    let once = choose(&once, P0, vec![island]);
    assert_eq!(once.player(P0).hand.len(), 3);
    // One discarded earlier this turn: two cards.
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let twice = attacked(&discard_for_life(&s, forest));
    let island = twice.find_in_hand(P0, &ISLAND).unwrap();
    let twice = choose(&twice, P0, vec![island]);
    assert_eq!(twice.player(P0).hand.len(), 3);
    assert!(twice.find_in_hand(P0, &MOUNTAIN).is_some());
}

/// Jackal, Genius Geneticist: casting a creature spell with mana value
/// equal to its power copies it (the copy isn't legendary) and puts a
/// counter on Jackal; a spell with another mana value doesn't trigger.
#[test]
fn jackal_copies_creature_spells_matching_its_power() {
    let s = Scenario::new()
        .battlefield(P0, &[JACKAL_GENIUS_GENETICIST])
        .hand(P0, &[LLANOWAR_ELVES, MARY_JANE_WATSON, BEAR_CUB])
        .mana(P0, ManaType::Green, 7)
        .build();
    let jackal = s
        .find_on_battlefield(P0, &JACKAL_GENIUS_GENETICIST)
        .unwrap();
    let wrong = cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool());
    assert_eq!(wrong.stack.len(), 1, "mana value 2, power 1");
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.find_all_on_battlefield(P0, &LLANOWAR_ELVES).len(), 2);
    assert_eq!(s.power(jackal), Some(2));
    // Now power 2: legendary Mary Jane is copied, and both stay.
    let s = cast(&s, P0, &MARY_JANE_WATSON, vec![], Payment::from_pool());
    let s = resolve_top(&resolve_top(&resolve_top(&s)));
    assert_eq!(s.pending, None, "no legend rule choice");
    assert_eq!(s.find_all_on_battlefield(P0, &MARY_JANE_WATSON).len(), 2);
    assert_eq!(s.power(jackal), Some(3));
}

/// Kraven, Proud Predator: its power is the greatest mana value among
/// permanents you control (itself: 3; with Serra Angel: 5).
#[test]
fn kraven_proud_predator_has_the_greatest_mana_value_as_power() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAVEN_PROUD_PREDATOR])
        .build();
    let kraven = s.find_on_battlefield(P0, &KRAVEN_PROUD_PREDATOR).unwrap();
    assert_eq!((s.power(kraven), s.toughness(kraven)), (Some(3), Some(4)));
    let s = Scenario::new()
        .battlefield(P0, &[KRAVEN_PROUD_PREDATOR, SERRA_ANGEL])
        .build();
    let kraven = s.find_on_battlefield(P0, &KRAVEN_PROUD_PREDATOR).unwrap();
    assert_eq!(s.power(kraven), Some(5));
}

/// Kraven the Hunter: an opponent's creature with the greatest power among
/// that player's creatures dies: draw a card and put a +1/+1 counter on
/// Kraven; a smaller one dying does nothing.
#[test]
fn kraven_the_hunter_rewards_killing_the_biggest_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[KRAVEN_THE_HUNTER, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB, LLANOWAR_ELVES])
        .hand(P0, &[LIGHTNING_BOLT])
        .library(P0, &[FOREST])
        .build();
    let kraven = s.find_on_battlefield(P0, &KRAVEN_THE_HUNTER).unwrap();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let bolt = |target: ObjectId| {
        resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(target)],
            Payment::tap(&[mountain]),
        ))
    };
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let small = bolt(elves);
    assert!(small.find_in_graveyard(P1, &LLANOWAR_ELVES).is_some());
    assert!(small.stack.is_empty(), "not the greatest power");
    let bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let s = bolt(bear);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(counters(&s, kraven), 1);
}

/// Mary Jane Watson: a Spider you control entering draws a card, only once
/// each turn.
#[test]
fn mary_jane_draws_for_a_spider_once_each_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[MARY_JANE_WATSON])
        .card_in_hand(P0, test_creature("First Spider", &["Spider"]))
        .card_in_hand(P0, test_creature("Second Spider", &["Spider"]))
        .library(P0, &[FOREST, ISLAND])
        .build();
    let first = s.find_in_hand_named(P0, "First Spider").unwrap();
    let s = resolve_top(&cast_from(&s, P0, first, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    let second = s.find_in_hand_named(P0, "Second Spider").unwrap();
    let s = resolve_top(&cast_from(&s, P0, second, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty(), "only once each turn");
}

/// Mister Negative: entering, you may exchange life totals with target
/// opponent; if you lost life, draw that many cards. Gaining life draws
/// nothing; declining changes nothing.
#[test]
fn mister_negative_exchanges_life_totals_and_draws_the_loss() {
    let enter = |mine: i32, theirs: i32| {
        let s = Scenario::new()
            .life(P0, mine)
            .life(P1, theirs)
            .hand(P0, &[MISTER_NEGATIVE])
            .mana(P0, ManaType::White, 1)
            .mana(P0, ManaType::Black, 1)
            .mana(P0, ManaType::Colorless, 5)
            .unknown_library(P0, 20)
            .build();
        let s = resolve_top(&cast(
            &s,
            P0,
            &MISTER_NEGATIVE,
            vec![],
            Payment::from_pool(),
        ));
        let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        resolve_top(&s)
    };
    let s = enter(20, 5);
    let yes = option(&s, P0, 1);
    assert_eq!((yes.player(P0).life, yes.player(P1).life), (5, 20));
    assert_eq!(yes.player(P0).hand.len(), 15);
    let no = option(&s, P0, 0);
    assert_eq!((no.player(P0).life, no.player(P1).life), (20, 5));
    assert_eq!(no.player(P0).hand.len(), 0);

    let gained = option(&enter(5, 20), P0, 1);
    assert_eq!((gained.player(P0).life, gained.player(P1).life), (20, 5));
    assert_eq!(gained.player(P0).hand.len(), 0);
}

/// Mister Negative: a player who can't gain life can't exchange with a
/// player with a lower total, so nothing is lost and nothing is drawn.
#[test]
fn mister_negative_draws_nothing_when_the_exchange_cannot_happen() {
    let s = Scenario::new()
        .life(P0, 20)
        .life(P1, 5)
        .battlefield(P1, &[LEYLINE_OF_PUNISHMENT])
        .hand(P0, &[MISTER_NEGATIVE])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 5)
        .unknown_library(P0, 20)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &MISTER_NEGATIVE,
        vec![],
        Payment::from_pool(),
    ));
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 1);
    assert_eq!((s.player(P0).life, s.player(P1).life), (20, 5));
    assert_eq!(s.player(P0).hand.len(), 0);
}

/// Mob Lookout: entering, target creature you control connives: a nonland
/// discard puts a +1/+1 counter on it, a land doesn't.
#[test]
fn mob_lookout_makes_a_creature_connive() {
    let connive = |drawn: OracleId| {
        let s = Scenario::new()
            .battlefield(P0, &[BEAR_CUB])
            .hand(P0, &[MOB_LOOKOUT])
            .mana(P0, ManaType::Blue, 2)
            .library(P0, std::slice::from_ref(&drawn))
            .build();
        let bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
        let s = resolve_top(&cast(&s, P0, &MOB_LOOKOUT, vec![], Payment::from_pool()));
        let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
        assert!(
            s.find_in_graveyard(P0, &drawn).is_some(),
            "drew and discarded"
        );
        counters(&s, bear)
    };
    assert_eq!(connive(LLANOWAR_ELVES), 1);
    assert_eq!(connive(FOREST), 0);
}

/// Morbius the Living Vampire: "{U}{B}, Exile this card from your
/// graveyard: Look at the top three cards of your library. Put one of them
/// into your hand and the rest on the bottom of your library in any order."
#[test]
fn morbius_digs_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[ISLAND, SWAMP])
        .graveyard(P0, &[MORBIUS_THE_LIVING_VAMPIRE])
        .library(P0, &[FOREST, MOUNTAIN, PLAINS, BEAR_CUB])
        .build();
    let morbius = s
        .find_in_graveyard(P0, &MORBIUS_THE_LIVING_VAMPIRE)
        .unwrap();
    let lands = [
        s.find_on_battlefield(P0, &ISLAND).unwrap(),
        s.find_on_battlefield(P0, &SWAMP).unwrap(),
    ];
    let index = ability_index(&s, morbius, "Look at the top three");
    let s = activate(&s, P0, morbius, index, vec![], Payment::tap(&lands)).unwrap();
    assert!(s.player(P0).graveyard.is_empty(), "exiled as a cost");
    let s = resolve_top(&s);
    let mountain = s.player(P0).library[1];
    let s = choose(&s, P0, vec![mountain]);
    let s = if s.pending.is_some() {
        let rest = s.player(P0).library[..2].to_vec();
        choose(&s, P0, rest)
    } else {
        s
    };
    assert_eq!(s.pending, None);
    assert!(s.find_in_hand(P0, &MOUNTAIN).is_some());
    let top = s.player(P0).library[0];
    assert_eq!(s.object(top).unwrap().card.oracle_id, Some(BEAR_CUB));
    assert_eq!(s.player(P0).library.len(), 3);
}

/// Prowler, Clawed Thief: another Villain you control entering makes it
/// connive (a nonland discard: a +1/+1 counter); a non-Villain doesn't.
#[test]
fn prowler_connives_when_another_villain_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[PROWLER_CLAWED_THIEF])
        .card_in_hand(P0, test_creature("Test Villain", &["Human", "Villain"]))
        .card_in_hand(P0, test_creature("Test Citizen", &["Human", "Citizen"]))
        .library(P0, &[LLANOWAR_ELVES])
        .build();
    let prowler = s.find_on_battlefield(P0, &PROWLER_CLAWED_THIEF).unwrap();
    let citizen = s.find_in_hand_named(P0, "Test Citizen").unwrap();
    let s = resolve_top(&cast_from(&s, P0, citizen, vec![], Payment::default()).unwrap());
    assert!(s.stack.is_empty(), "not a Villain");
    let villain = s.find_in_hand_named(P0, "Test Villain").unwrap();
    let s = resolve_top(&cast_from(&s, P0, villain, vec![], Payment::default()).unwrap());
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &LLANOWAR_ELVES).is_some());
    assert_eq!(counters(&s, prowler), 1);
}

/// Rhino, Barreling Brute: attacking draws a card only if you've cast a
/// spell with mana value 4 or greater this turn.
#[test]
fn rhino_draws_after_a_big_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[RHINO_BARRELING_BRUTE])
        .hand(P0, &[SERRA_ANGEL])
        .mana(P0, ManaType::White, 5)
        .library(P0, &[FOREST])
        .build();
    let rhino = s.find_on_battlefield(P0, &RHINO_BARRELING_BRUTE).unwrap();
    let plain = attack(&to_attack(&s), P0, &[rhino], P1);
    assert!(plain.stack.is_empty(), "no big spell this turn");
    let s = resolve_top(&cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool()));
    let s = attack(&to_attack(&s), P0, &[rhino], P1);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &FOREST).is_some());
}

/// Rhino's Rampage: your creature gets +1/+0 and fights; excess damage to
/// the opponent's creature lets you destroy up to one noncreature artifact
/// with mana value 3 or less; no excess, no trigger.
#[test]
fn rhinos_rampage_fights_and_destroys_an_artifact_on_excess() {
    let s = Scenario::new()
        .battlefield(P0, &[SERRA_ANGEL, BEAR_CUB, MOUNTAIN])
        .battlefield(P1, &[BEAR_CUB, SERRA_ANGEL, GILDED_LOTUS])
        .permanent(P1, cards::token(&cards::token_ids::TREASURE).unwrap())
        .hand(P0, &[RHINOS_RAMPAGE])
        .build();
    let mountain = s.find_on_battlefield(P0, &MOUNTAIN).unwrap();
    let rampage = |mine: ObjectId, theirs: ObjectId| {
        resolve_top(&cast(
            &s,
            P0,
            &RHINOS_RAMPAGE,
            vec![Target::Object(mine), Target::Object(theirs)],
            Payment::tap(&[mountain]),
        ))
    };
    let my_angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let my_bear = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    let their_bear = s.find_on_battlefield(P1, &BEAR_CUB).unwrap();
    let their_angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let treasure = s.find_on_battlefield_named(P1, "Treasure Token").unwrap();
    let lotus = s.find_on_battlefield(P1, &GILDED_LOTUS).unwrap();

    // 5 damage to a 2/2: excess.
    let s1 = rampage(my_angel, their_bear);
    assert!(s1.find_in_graveyard(P1, &BEAR_CUB).is_some());
    assert_eq!(s1.object(my_angel).unwrap().damage, 2);
    assert!(matches!(s1.pending, Some(Decision::TriggerTargets { .. })));
    assert!(
        apply(
            &s1,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(lotus)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "mana value 5"
    );
    let s1 = resolve_top(&choose_targets(&s1, P0, vec![Target::Object(treasure)]));
    assert!(s1.find_on_battlefield_named(P1, "Treasure Token").is_none());

    // 3 damage to a 4/4: no excess, no trigger.
    let s2 = rampage(my_bear, their_angel);
    assert_eq!(s2.object(their_angel).unwrap().damage, 3);
    assert!(s2.stack.is_empty() && s2.pending.is_none());
}

// ----- Collector numbers 143–160 ---------------------------------------------

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Passes until the active player is asked to declare attackers.
fn to_attacks(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    })
}

/// Passes until something is on the stack.
fn until_stack(s: &GameState) -> GameState {
    advance_until(s, |s| !s.stack.is_empty())
}

/// Scarlet Spider, Kaine: menace; "When Scarlet Spider enters, you may
/// discard a card. If you do, put a +1/+1 counter on him."; mayhem {B/R}.
#[test]
fn scarlet_spider_kaine_discards_for_a_counter() {
    let s = Scenario::new()
        .hand(P0, &[SCARLET_SPIDER_KAINE, FOREST])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SCARLET_SPIDER_KAINE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    let kaine = bf(&s, P0, &SCARLET_SPIDER_KAINE);
    assert!(s.has_keyword(kaine, Keyword::Menace));
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let discarded = choose(&s, P0, vec![forest]);
    assert!(discarded.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(plus_counters(&discarded, kaine), 1);
    assert_eq!(discarded.power(kaine), Some(3));
    let kept = choose(&s, P0, vec![]);
    assert!(kept.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(plus_counters(&kept, kaine), 0);
}

#[test]
fn scarlet_spider_kaine_is_cast_for_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[SCARLET_SPIDER_KAINE])
        .mana(P0, ManaType::Red, 1)
        .build();
    let card = s.find_in_hand(P0, &SCARLET_SPIDER_KAINE).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &SCARLET_SPIDER_KAINE).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &SCARLET_SPIDER_KAINE).is_some());
}

/// Shriek, Treblemaker: "At the beginning of your first main phase, you may
/// discard a card. When you do, target creature can't block this turn."
#[test]
fn shriek_discards_so_a_creature_cant_block() {
    let s = Scenario::new()
        .turn(2)
        .step(Step::Upkeep)
        .battlefield(P0, &[SHRIEK_TREBLEMAKER])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[FOREST])
        .unknown_library(P0, 3)
        .build();
    let s = until_stack(&s);
    assert_eq!(s.turn.step, Step::PrecombatMain);
    let s = resolve_top(&s);
    let shriek = bf(&s, P0, &SHRIEK_TREBLEMAKER);
    let bear = bf(&s, P1, &BEAR_CUB);
    let block = |s: &GameState| {
        let s = attack(&to_attacks(s), P0, &[shriek], P1);
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: shriek,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
    };

    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let discarded = choose(&s, P0, vec![forest]);
    let discarded = resolve_top(&choose_targets(&discarded, P0, vec![Target::Object(bear)]));
    assert!(block(&discarded).is_err(), "the Bear can't block");

    let kept = choose(&s, P0, vec![]);
    assert!(kept.stack.is_empty(), "no reflexive trigger");
    assert!(block(&kept).is_ok());
}

/// Shriek: "Sonic Blast — Whenever a creature an opponent controls dies,
/// Shriek deals 1 damage to that player." Not for your own creatures.
#[test]
fn shriek_deals_one_damage_when_an_opponents_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[SHRIEK_TREBLEMAKER, SAVANNAH_LIONS])
        .battlefield(P1, &[BEAR_CUB])
        .hand(P0, &[LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::Red, 2)
        .build();
    let bear = bf(&s, P1, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bear)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "Sonic Blast");
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).life, 19);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(lions)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some());
    assert!(s.stack.is_empty(), "your own creature doesn't trigger it");
    assert_eq!(s.player(P0).life, 20);
}

/// Silk, Web Weaver: web-slinging {1}{G}{W}; "Whenever you cast a creature
/// spell, create a 1/1 green and white Human Citizen creature token." (not
/// a noncreature spell).
#[test]
fn silk_makes_a_citizen_for_each_creature_spell() {
    let s = Scenario::new()
        .battlefield(P0, &[SILK_WEB_WEAVER])
        .hand(P0, &[LLANOWAR_ELVES, GIANT_GROWTH])
        .mana(P0, ManaType::Green, 2)
        .build();
    let silk = bf(&s, P0, &SILK_WEB_WEAVER);
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2, "the spell and Silk's trigger");
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Human Citizen Token")
            .is_some()
    );
    let s = resolve_top(&s);
    let s = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(silk)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 1, "no trigger for a noncreature spell");
}

#[test]
fn silk_is_cast_with_web_slinging() {
    let s = Scenario::new()
        .battlefield_tapped(P0, &[BEAR_CUB])
        .hand(P0, &[SILK_WEB_WEAVER])
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::White, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SILK_WEB_WEAVER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Return(bear)],
            alternative: Some(AlternativeCost::WebSlinging),
            ..Payment::from_pool()
        },
    ));
    assert!(s.find_on_battlefield(P0, &SILK_WEB_WEAVER).is_some());
    assert!(s.find_in_hand(P0, &BEAR_CUB).is_some());
}

/// Silk: "{3}{G}{W}: Creatures you control get +2/+2 and gain vigilance
/// until end of turn."
#[test]
fn silk_pumps_the_team_and_grants_vigilance() {
    let s = Scenario::new()
        .battlefield(P0, &[SILK_WEB_WEAVER, BEAR_CUB])
        .battlefield(P1, &[SAVANNAH_LIONS])
        .mana(P0, ManaType::Green, 4)
        .mana(P0, ManaType::White, 1)
        .build();
    let silk = bf(&s, P0, &SILK_WEB_WEAVER);
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P1, &SAVANNAH_LIONS);
    let index = ability_index(&s, silk, "{3}{G}{W}");
    let s = resolve_top(&activate(&s, P0, silk, index, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.power(bear), Some(4));
    assert_eq!(s.toughness(bear), Some(4));
    assert_eq!(s.power(silk), Some(5));
    assert!(s.has_keyword(bear, Keyword::Vigilance));
    assert!(s.has_keyword(silk, Keyword::Vigilance));
    assert_eq!(s.power(lions), Some(2));
    assert!(!s.has_keyword(lions, Keyword::Vigilance));
}

/// Skyward Spider: ward {2}; "This creature has flying as long as it's
/// modified."
#[test]
fn skyward_spider_flies_while_modified() {
    let s = Scenario::new().battlefield(P0, &[SKYWARD_SPIDER]).build();
    let spider = bf(&s, P0, &SKYWARD_SPIDER);
    assert!(!s.has_keyword(spider, Keyword::Flying));
    assert!(s.abilities_of(spider).iter().any(|a| matches!(
        a,
        Ability::Triggered(t) if t.text.as_deref().is_some_and(|t| t.starts_with("Ward {2}"))
    )));
    let s = Scenario::new()
        .battlefield(P0, &[SKYWARD_SPIDER])
        .counters(P0, &SKYWARD_SPIDER, CounterKind::PlusOnePlusOne, 1)
        .build();
    let spider = bf(&s, P0, &SKYWARD_SPIDER);
    assert!(s.has_keyword(spider, Keyword::Flying));
}

/// SP//dr, Piloted by Peni: vigilance; "When SP//dr enters, put a +1/+1
/// counter on target creature."
#[test]
fn sp_dr_puts_a_counter_on_target_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .hand(P0, &[SP_DR_PILOTED_BY_PENI])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = resolve_top(&cast(
        &s,
        P0,
        &SP_DR_PILOTED_BY_PENI,
        vec![],
        Payment::from_pool(),
    ));
    let spdr = bf(&s, P0, &SP_DR_PILOTED_BY_PENI);
    assert!(s.has_keyword(spdr, Keyword::Vigilance));
    assert!(
        s.characteristics(spdr)
            .unwrap()
            .types
            .contains(&CardType::Artifact)
    );
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
}

/// SP//dr: "Whenever a modified creature you control deals combat damage
/// to a player, draw a card." The unmodified Lions don't draw.
#[test]
fn sp_dr_draws_for_modified_creatures_dealing_combat_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SP_DR_PILOTED_BY_PENI, BEAR_CUB, SAVANNAH_LIONS])
        .counters(P0, &BEAR_CUB, CounterKind::PlusOnePlusOne, 1)
        .library(P0, &[FOREST, ISLAND])
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let lions = bf(&s, P0, &SAVANNAH_LIONS);
    let s = attack(&to_attacks(&s), P0, &[bear, lions], P1);
    let s = until_stack(&s);
    assert_eq!(s.turn.step, Step::CombatDamage);
    assert_eq!(s.stack.len(), 1, "only the modified Bear");
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P1).life, 20 - 3 - 2);
}

/// Spider Manifestation: reach; "{T}: Add {R} or {G}."; "Whenever you cast
/// a spell with mana value 4 or greater, untap this creature."
#[test]
fn spider_manifestation_untaps_for_big_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_MANIFESTATION])
        .hand(P0, &[SERRA_ANGEL, GIANT_GROWTH])
        .mana(P0, ManaType::White, 5)
        .build();
    let spider = bf(&s, P0, &SPIDER_MANIFESTATION);
    assert!(s.has_keyword(spider, Keyword::Reach));
    let mana = s
        .abilities_of(spider)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let s = activate_for_mana(&s, P0, spider, mana, Payment::default(), ManaType::Green).unwrap();
    assert!(s.object(spider).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    let small = cast(
        &s,
        P0,
        &GIANT_GROWTH,
        vec![Target::Object(spider)],
        Payment::from_pool(),
    );
    assert_eq!(small.stack.len(), 1, "mana value 1: no trigger");
    let s = cast(&s, P0, &SERRA_ANGEL, vec![], Payment::from_pool());
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert!(!s.object(spider).unwrap().tapped);
}

/// Spider-Girl, Legacy Hero: "During your turn, Spider-Girl has flying.";
/// "When Spider-Girl leaves the battlefield, create a 1/1 green and white
/// Human Citizen creature token."
#[test]
fn spider_girl_flies_on_your_turn_and_leaves_a_citizen() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_GIRL_LEGACY_HERO])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Red, 1)
        .build();
    let girl = bf(&s, P0, &SPIDER_GIRL_LEGACY_HERO);
    assert!(s.has_keyword(girl, Keyword::Flying));
    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPIDER_GIRL_LEGACY_HERO])
        .build();
    let their_girl = bf(&theirs, P0, &SPIDER_GIRL_LEGACY_HERO);
    assert!(!theirs.has_keyword(their_girl, Keyword::Flying));

    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(girl)],
        Payment::from_pool(),
    ));
    assert_eq!(s.stack.len(), 1, "the leaves trigger");
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield_named(P0, "Human Citizen Token")
            .is_some()
    );
}

/// Spider-Man 2099: "You can't cast Spider-Man 2099 during your first,
/// second, or third turns of the game."; double strike, vigilance.
#[test]
fn spider_man_2099_cant_be_cast_before_your_fourth_turn() {
    let position = |turns: u32| {
        Scenario::new()
            .turns_taken(P0, turns)
            .hand(P0, &[SPIDER_MAN_2099])
            .mana(P0, ManaType::Blue, 1)
            .mana(P0, ManaType::Red, 1)
            .build()
    };
    let early = position(3);
    assert!(try_cast(&early, P0, &SPIDER_MAN_2099, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast(
        &position(4),
        P0,
        &SPIDER_MAN_2099,
        vec![],
        Payment::from_pool(),
    ));
    let spidey = bf(&s, P0, &SPIDER_MAN_2099);
    assert!(s.has_keyword(spidey, Keyword::DoubleStrike));
    assert!(s.has_keyword(spidey, Keyword::Vigilance));
}

/// Spider-Man 2099: "At the beginning of your end step, if you've played a
/// land or cast a spell this turn from anywhere other than your hand,
/// Spider-Man 2099 deals damage equal to his power to any target." A spell
/// cast for mayhem from the graveyard counts; one from the hand doesn't.
#[test]
fn spider_man_2099_deals_damage_after_a_spell_from_elsewhere() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_MAN_2099])
        .permanent(P0, discarder())
        .hand(P0, &[SCARLET_SPIDER_KAINE, LLANOWAR_ELVES])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let to_end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::End);

    let from_hand = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let from_hand = to_end(&from_hand);
    assert!(
        from_hand.stack.is_empty() && from_hand.pending.is_none(),
        "{:?} {:?}",
        from_hand.pending,
        from_hand
            .log
            .iter()
            .map(|l| l.render())
            .rev()
            .take(8)
            .collect::<Vec<_>>()
    );

    let card = s.find_in_hand(P0, &SCARLET_SPIDER_KAINE).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &SCARLET_SPIDER_KAINE).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    // Kaine resolves; his enter trigger's discard is declined.
    let s = choose(&resolve_top(&resolve_top(&s)), P0, vec![]);
    let s = to_end(&s);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(s.player(P1).life, 18);
}

/// Looking back at a `SpellCast` event, "a spell cast this turn from
/// anywhere other than your hand" (`ObjectFilter::spell().not_cast_from_hand()`
/// in `Condition::Happened`) doesn't hold for a spell cast from the hand.
#[test]
fn happened_spell_not_cast_from_hand_ignores_spells_from_the_hand() {
    use mtg_engine::event::{EventFilter, EventKind, Window};
    let watcher = CardDefinition::enchantment(OracleId::new("test-watcher"), "Watcher", "{0}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Happened {
                    event: EventFilter::new(EventKind::SpellCast)
                        .by(Who::You)
                        .object(ObjectFilter::spell().not_cast_from_hand()),
                    window: Window::ThisTurn,
                },
                vec![],
                Effect::gain_life(1),
            )
            .with_text("Watcher."),
        );
    let s = Scenario::new()
        .permanent(P0, watcher)
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert!(s.stack.is_empty(), "the Elves were cast from the hand");
}

/// Spider-Man India: "Pavitr's Sevā — Whenever you cast a creature spell,
/// put a +1/+1 counter on target creature you control. It gains flying
/// until end of turn."
#[test]
fn spider_man_india_grows_and_lifts_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_MAN_INDIA, BEAR_CUB])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let s = cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bear)]));
    assert_eq!(plus_counters(&s, bear), 1);
    assert!(s.has_keyword(bear, Keyword::Flying));
}

/// Spider-Woman, Stunning Savior: flying; "Venom Blast — Artifacts and
/// creatures your opponents control enter tapped." Their lands and your
/// creatures enter untapped.
#[test]
fn spider_woman_taps_opponents_artifacts_and_creatures() {
    let trinket = CardDefinition::artifact(OracleId::new("test-trinket"), "Trinket", "{0}");
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SPIDER_WOMAN_STUNNING_SAVIOR])
        .hand(P1, &[BEAR_CUB, FOREST])
        .card_in_hand(P1, trinket)
        .mana(P1, ManaType::Green, 2)
        .build();
    let woman = bf(&s, P0, &SPIDER_WOMAN_STUNNING_SAVIOR);
    assert!(s.has_keyword(woman, Keyword::Flying));
    let s = resolve_top(&cast(&s, P1, &BEAR_CUB, vec![], Payment::from_pool()));
    assert!(s.object(bf(&s, P1, &BEAR_CUB)).unwrap().tapped);
    let card = s.find_in_hand_named(P1, "Trinket").unwrap();
    let s = resolve_top(&cast_from(&s, P1, card, vec![], Payment::from_pool()).unwrap());
    let trinket = s.find_on_battlefield_named(P1, "Trinket").unwrap();
    assert!(s.object(trinket).unwrap().tapped);
    let s = play_land(&s, P1, &FOREST);
    assert!(!s.object(bf(&s, P1, &FOREST)).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[SPIDER_WOMAN_STUNNING_SAVIOR])
        .hand(P0, &[LLANOWAR_ELVES])
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = resolve_top(&cast(&s, P0, &LLANOWAR_ELVES, vec![], Payment::from_pool()));
    assert!(!s.object(bf(&s, P0, &LLANOWAR_ELVES)).unwrap().tapped);
}

/// The Spot, Living Portal: "When The Spot enters, exile up to one target
/// nonland permanent and up to one target nonland permanent card from a
/// graveyard."; "When The Spot dies, put him on the bottom of his owner's
/// library. If you do, return the exiled cards to their owners' hands."
#[test]
fn the_spot_exiles_and_returns_the_cards_when_he_dies() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .graveyard(P1, &[BEAR_CUB, FOREST])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[THE_SPOT_LIVING_PORTAL, LIGHTNING_BOLT, SHOCK])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 1)
        .build();
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let bear = s.find_in_graveyard(P1, &BEAR_CUB).unwrap();
    let forest = s.find_in_graveyard(P1, &FOREST).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &THE_SPOT_LIVING_PORTAL,
        vec![],
        Payment::from_pool(),
    ));
    let land = apply(
        &s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![Target::Object(angel), Target::Object(forest)],
        },
        &ApplyFlags::NONE,
    );
    assert!(land.is_err(), "a land card isn't a nonland permanent card");
    let s = resolve_top(&choose_targets(
        &s,
        P0,
        vec![Target::Object(angel), Target::Object(bear)],
    ));
    exiled(&s, &SERRA_ANGEL);
    exiled(&s, &BEAR_CUB);
    let spot = bf(&s, P0, &THE_SPOT_LIVING_PORTAL);

    // Bolt and Shock: 5 damage to the 4/4.
    let mountains = s.find_all_on_battlefield(P0, &MOUNTAIN);
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(spot)],
        Payment::tap(&mountains[..1]),
    ));
    let s = resolve_top(&cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(spot)],
        Payment::tap(&mountains[1..]),
    ));
    assert_eq!(s.stack.len(), 1, "the dies trigger");
    let s = resolve_top(&s);
    let library = &s.player(P0).library;
    assert_eq!(
        s.object(*library.last().unwrap())
            .unwrap()
            .card
            .oracle_id
            .as_ref(),
        Some(&THE_SPOT_LIVING_PORTAL),
        "on the bottom"
    );
    assert!(s.find_in_hand(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_in_hand(P1, &BEAR_CUB).is_some());
}

/// Sun-Spider, Nimble Webber: "During your turn, Sun-Spider has flying.";
/// "When Sun-Spider enters, search your library for an Aura or Equipment
/// card, reveal it, put it into your hand, then shuffle."
#[test]
fn sun_spider_finds_an_aura_or_equipment() {
    let s = Scenario::new()
        .hand(P0, &[SUN_SPIDER_NIMBLE_WEBBER])
        .library(P0, &[FOREST, PACIFISM, HUNTERS_AXE])
        .mana(P0, ManaType::White, 4)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SUN_SPIDER_NIMBLE_WEBBER,
        vec![],
        Payment::from_pool(),
    )));
    let sun = bf(&s, P0, &SUN_SPIDER_NIMBLE_WEBBER);
    assert!(s.has_keyword(sun, Keyword::Flying));
    let forest = in_library(&s, &FOREST);
    let not_found = apply(
        &s,
        GameAction::ChooseObjects {
            player: P0,
            objects: vec![forest],
        },
        &ApplyFlags::NONE,
    );
    assert!(not_found.is_err(), "a Forest is neither");
    let aura = choose(&s, P0, vec![in_library(&s, &PACIFISM)]);
    assert!(aura.find_in_hand(P0, &PACIFISM).is_some());
    let equipment = choose(&s, P0, vec![in_library(&s, &HUNTERS_AXE)]);
    assert!(equipment.find_in_hand(P0, &HUNTERS_AXE).is_some());

    let theirs = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[SUN_SPIDER_NIMBLE_WEBBER])
        .build();
    let sun = bf(&theirs, P0, &SUN_SPIDER_NIMBLE_WEBBER);
    assert!(!theirs.has_keyword(sun, Keyword::Flying));
}

fn in_library(s: &GameState, card: &OracleId) -> ObjectId {
    s.players
        .iter()
        .flat_map(|p| p.library.iter().copied())
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(card))
        .unwrap_or_else(|| panic!("{card} not in a library"))
}

/// Symbiote Spider-Man: "Whenever this creature deals combat damage to a
/// player, look at that many cards from the top of your library. Put one of
/// them into your hand and the rest into your graveyard."
#[test]
fn symbiote_spider_man_digs_as_deep_as_its_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[SYMBIOTE_SPIDER_MAN])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .build();
    let symbiote = bf(&s, P0, &SYMBIOTE_SPIDER_MAN);
    let s = attack(&to_attacks(&s), P0, &[symbiote], P1);
    let s = resolve_top(&until_stack(&s));
    let swamp = in_library(&s, &SWAMP);
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![swamp],
            },
            &ApplyFlags::NONE,
        )
        .is_err(),
        "only the top two"
    );
    let s = choose(&s, P0, vec![in_library(&s, &ISLAND)]);
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
    assert!(s.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).library.len(), 1);
}

/// Symbiote Spider-Man: "Find New Host — {2}{U/B}, Exile this card from
/// your graveyard: Put a +1/+1 counter on target creature you control. It
/// gains this card's other abilities. Activate only as a sorcery."
#[test]
fn symbiote_spider_man_finds_a_new_host() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SYMBIOTE_SPIDER_MAN])
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let card = s.find_in_graveyard(P0, &SYMBIOTE_SPIDER_MAN).unwrap();
    let index = ability_index(&s, card, "Find New Host");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    exiled(&s, &SYMBIOTE_SPIDER_MAN);
    assert_eq!(plus_counters(&s, bear), 1);
    // The 3/3 Bear now digs three deep.
    let s = attack(&to_attacks(&s), P0, &[bear], P1);
    let s = resolve_top(&until_stack(&s));
    let s = choose(&s, P0, vec![in_library(&s, &SWAMP)]);
    assert!(s.find_in_hand(P0, &SWAMP).is_some());
    assert_eq!(s.player(P0).graveyard.len(), 2);
    assert_eq!(s.player(P0).library.len(), 1);
}

#[test]
fn symbiote_spider_man_finds_a_new_host_only_as_a_sorcery() {
    let s = Scenario::new()
        .step(Step::BeginningOfCombat)
        .battlefield(P0, &[BEAR_CUB])
        .graveyard(P0, &[SYMBIOTE_SPIDER_MAN])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let bear = bf(&s, P0, &BEAR_CUB);
    let card = s.find_in_graveyard(P0, &SYMBIOTE_SPIDER_MAN).unwrap();
    let index = ability_index(&s, card, "Find New Host");
    assert!(
        activate(
            &s,
            P0,
            card,
            index,
            vec![Target::Object(bear)],
            Payment::from_pool(),
        )
        .is_err()
    );
}

/// Ultimate Green Goblin: "At the beginning of your upkeep, discard a card,
/// then create a Treasure token."; mayhem {2}{B/R}.
#[test]
fn ultimate_green_goblin_discards_then_makes_a_treasure() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ULTIMATE_GREEN_GOBLIN])
        .hand(P0, &[FOREST, ISLAND])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&until_stack(&s));
    let s = choose(&s, P0, vec![s.find_in_hand(P0, &ISLAND).unwrap()]);
    assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());

    // With no card to discard, still a Treasure.
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .battlefield(P0, &[ULTIMATE_GREEN_GOBLIN])
        .unknown_library(P0, 3)
        .build();
    let s = resolve_top(&until_stack(&s));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
}

#[test]
fn ultimate_green_goblin_is_cast_for_mayhem() {
    let s = Scenario::new()
        .permanent(P0, discarder())
        .hand(P0, &[ULTIMATE_GREEN_GOBLIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let card = s.find_in_hand(P0, &ULTIMATE_GREEN_GOBLIN).unwrap();
    let s = discard_for_life(&s, card);
    let card = s.find_in_graveyard(P0, &ULTIMATE_GREEN_GOBLIN).unwrap();
    let s = cast_from(
        &s,
        P0,
        card,
        vec![],
        Payment {
            alternative: Some(AlternativeCost::Mayhem),
            ..Payment::from_pool()
        },
    )
    .unwrap();
    let s = resolve_top(&s);
    assert!(s.find_on_battlefield(P0, &ULTIMATE_GREEN_GOBLIN).is_some());
}

/// Vulture, Scheming Scavenger: flying; "Whenever Vulture attacks, other
/// Villains you control gain flying until end of turn."
#[test]
fn vulture_gives_other_villains_flying() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[VULTURE_SCHEMING_SCAVENGER, SHRIEK_TREBLEMAKER, BEAR_CUB],
        )
        .build();
    let vulture = bf(&s, P0, &VULTURE_SCHEMING_SCAVENGER);
    let shriek = bf(&s, P0, &SHRIEK_TREBLEMAKER);
    let bear = bf(&s, P0, &BEAR_CUB);
    assert!(s.has_keyword(vulture, Keyword::Flying));
    assert!(!s.has_keyword(shriek, Keyword::Flying));
    let s = attack(&to_attacks(&s), P0, &[vulture], P1);
    let s = resolve_top(&s);
    assert!(s.has_keyword(shriek, Keyword::Flying));
    assert!(!s.has_keyword(bear, Keyword::Flying));
}

/// Web-Warriors: "When this creature enters, put a +1/+1 counter on each
/// other creature you control."
#[test]
fn web_warriors_puts_counters_on_your_other_creatures() {
    let s = Scenario::new()
        .battlefield(P0, &[BEAR_CUB, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[WEB_WARRIORS])
        .mana(P0, ManaType::Green, 5)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &WEB_WARRIORS,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(plus_counters(&s, bf(&s, P0, &BEAR_CUB)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &SAVANNAH_LIONS)), 1);
    assert_eq!(plus_counters(&s, bf(&s, P0, &WEB_WARRIORS)), 0);
    assert_eq!(plus_counters(&s, bf(&s, P1, &SERRA_ANGEL)), 0);
}

/// Wraith, Vicious Vigilante: double strike; "Fear Gas — Wraith can't be
/// blocked."
#[test]
fn wraith_cant_be_blocked_and_strikes_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[WRAITH_VICIOUS_VIGILANTE])
        .battlefield(P1, &[BEAR_CUB])
        .build();
    let wraith = bf(&s, P0, &WRAITH_VICIOUS_VIGILANTE);
    let bear = bf(&s, P1, &BEAR_CUB);
    let s = attack(&to_attacks(&s), P0, &[wraith], P1);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    assert!(
        apply(
            &s,
            GameAction::declare_blockers(
                P1,
                vec![BlockDeclaration {
                    blocker: bear,
                    attacker: wraith,
                }],
            )
            .build(),
            &ApplyFlags::NONE,
        )
        .is_err()
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 18);
}
