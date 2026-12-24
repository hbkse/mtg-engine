//! Behaviour tests for the colourless Aether Revolt (AER) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Helpers ---------------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, P0, targets)
    } else {
        s.clone()
    };
    settle(&s)
}

/// Taps `creatures` to pay a crew cost.
fn tapping(creatures: &[ObjectId]) -> Payment {
    Payment {
        additional: vec![AdditionalCost::Tap(creatures.to_vec())],
        ..Payment::from_pool()
    }
}

fn named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents_controlled_by(player)
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.card.name == name))
        .count()
}

/// Activates the ability of `card` whose text contains `text`, paying from
/// the pool, and resolves the stack.
fn use_ability(s: &GameState, card: &OracleId, text: &str, targets: Vec<Target>) -> GameState {
    let id = s.find_on_battlefield(P0, card).unwrap();
    let i = ability_index(s, id, text);
    settle(&activate(s, P0, id, i, targets, Payment::from_pool()).unwrap())
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn with_energy(mut s: GameState, n: u32) -> GameState {
    s.player_mut(P0).set_energy(n);
    s
}

/// Crews `vehicle` with `crew` in the first main phase, attacks with it and
/// returns the state with its attack triggers on the stack (or asking for
/// targets).
fn crew_and_attack(s: &GameState, vehicle: ObjectId, crew: &[ObjectId]) -> GameState {
    let i = ability_index(s, vehicle, "Crew");
    let s = settle(&activate(s, P0, vehicle, i, vec![], tapping(crew)).unwrap());
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    attack(&s, P0, &[vehicle], P1)
}

fn with_option(mut payment: Payment, option: usize) -> Payment {
    payment.additional.insert(0, AdditionalCost::OneOf(option));
    payment
}

// ----- Vehicles ----------------------------------------------------------------

/// Consulate Dreadnought: a 7/11 Vehicle with crew 6.
#[test]
fn consulate_dreadnought_needs_six_power() {
    let s = Scenario::new()
        .battlefield(P0, &[CONSULATE_DREADNOUGHT, HILL_GIANT, SERRA_ANGEL])
        .build();
    let ship = s.find_on_battlefield(P0, &CONSULATE_DREADNOUGHT).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P0, &SERRA_ANGEL).unwrap();
    let i = ability_index(&s, ship, "Crew");
    assert!(activate(&s, P0, ship, i, vec![], tapping(&[giant])).is_err());
    let s = settle(&activate(&s, P0, ship, i, vec![], tapping(&[giant, angel])).unwrap());
    assert_eq!(pt(&s, ship), (Some(7), Some(11)));
}

/// Irontread Crusher: a 6/6 Vehicle with crew 3.
#[test]
fn irontread_crusher_crews_with_three() {
    let s = Scenario::new()
        .battlefield(P0, &[IRONTREAD_CRUSHER, HILL_GIANT])
        .build();
    let crusher = s.find_on_battlefield(P0, &IRONTREAD_CRUSHER).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&s, crusher, "Crew");
    let s = settle(&activate(&s, P0, crusher, i, vec![], tapping(&[giant])).unwrap());
    assert_eq!(pt(&s, crusher), (Some(6), Some(6)));
}

/// Heart of Kiran: flying, vigilance; crew 3 or remove a loyalty counter
/// from a planeswalker you control.
#[test]
fn heart_of_kiran_crews_with_loyalty() {
    let s = Scenario::new()
        .battlefield(P0, &[HEART_OF_KIRAN, DOVIN_BAAN])
        .build();
    let heart = s.find_on_battlefield(P0, &HEART_OF_KIRAN).unwrap();
    let dovin = s.find_on_battlefield(P0, &DOVIN_BAAN).unwrap();
    let i = ability_index(&s, heart, "Crew");
    let paid = Payment {
        additional: vec![
            AdditionalCost::OneOf(1),
            AdditionalCost::RemoveCountersOfKind(vec![(dovin, CounterKind::Loyalty, 1)]),
        ],
        ..Payment::from_pool()
    };
    let s = settle(&activate(&s, P0, heart, i, vec![], paid).unwrap());
    assert!(s.is_creature(heart));
    assert!(s.has_keyword(heart, Keyword::Flying));
    assert!(s.has_keyword(heart, Keyword::Vigilance));
    assert_eq!(s.object(dovin).unwrap().counter(&CounterKind::Loyalty), 2);
    // It still crews the usual way.
    let usual = Scenario::new()
        .battlefield(P0, &[HEART_OF_KIRAN, HILL_GIANT])
        .build();
    let heart = usual.find_on_battlefield(P0, &HEART_OF_KIRAN).unwrap();
    let giant = usual.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let i = ability_index(&usual, heart, "Crew");
    let usual = settle(
        &activate(
            &usual,
            P0,
            heart,
            i,
            vec![],
            with_option(tapping(&[giant]), 0),
        )
        .unwrap(),
    );
    assert!(usual.is_creature(heart));
}

/// Mobile Garrison: attacking untaps another artifact or creature you
/// control.
#[test]
fn mobile_garrison_untaps_something() {
    let s = Scenario::new()
        .battlefield(P0, &[MOBILE_GARRISON, GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let garrison = s.find_on_battlefield(P0, &MOBILE_GARRISON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = crew_and_attack(&s, garrison, &[bears, giant]);
    assert!(s.object(bears).unwrap().tapped);
    let s = target_trigger(&s, vec![Target::Object(bears)]);
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(giant).unwrap().tapped);
}

/// Peacewalker Colossus: {1}{W}: another Vehicle you control becomes an
/// artifact creature.
#[test]
fn peacewalker_colossus_animates_another_vehicle() {
    let s = Scenario::new()
        .battlefield(P0, &[PEACEWALKER_COLOSSUS, SKY_SKIFF])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let skiff = s.find_on_battlefield(P0, &SKY_SKIFF).unwrap();
    let colossus = s.find_on_battlefield(P0, &PEACEWALKER_COLOSSUS).unwrap();
    let s = use_ability(
        &s,
        &PEACEWALKER_COLOSSUS,
        "Another target Vehicle",
        vec![Target::Object(skiff)],
    );
    assert!(s.is_creature(skiff));
    assert!(!s.is_creature(colossus));
}

/// Untethered Express: trample; attacking puts a +1/+1 counter on it.
#[test]
fn untethered_express_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[UNTETHERED_EXPRESS, GRIZZLY_BEARS])
        .build();
    let express = s.find_on_battlefield(P0, &UNTETHERED_EXPRESS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&crew_and_attack(&s, express, &[bears]));
    assert_eq!(pt(&s, express), (Some(5), Some(5)));
    assert!(s.has_keyword(express, Keyword::Trample));
}

/// Aethersphere Harvester: two {E} when it enters; pay {E} for lifelink.
#[test]
fn aethersphere_harvester_gets_energy_and_lifelink() {
    let s = Scenario::new()
        .hand(P0, &[AETHERSPHERE_HARVESTER])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &AETHERSPHERE_HARVESTER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 2);
    let ship = s.find_on_battlefield(P0, &AETHERSPHERE_HARVESTER).unwrap();
    assert!(s.has_keyword(ship, Keyword::Flying) || !s.is_creature(ship));
    let s = use_ability(&s, &AETHERSPHERE_HARVESTER, "Pay {E}", vec![]);
    assert!(s.has_keyword(ship, Keyword::Lifelink));
    assert_eq!(s.player(P0).energy(), 1);
}

// ----- Artifact creatures -----------------------------------------------------------

/// Aegis Automaton: {4}{W}: return another target creature you control.
#[test]
fn aegis_automaton_bounces_another_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[AEGIS_AUTOMATON, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let aegis = s.find_on_battlefield(P0, &AEGIS_AUTOMATON).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let id = aegis;
    let i = ability_index(&s, id, "Return another");
    assert!(
        activate(
            &s,
            P0,
            id,
            i,
            vec![Target::Object(aegis)],
            Payment::from_pool()
        )
        .is_err(),
        "another creature"
    );
    let s = use_ability(
        &s,
        &AEGIS_AUTOMATON,
        "Return another",
        vec![Target::Object(bears)],
    );
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Augmenting Automaton: {1}{B}: +1/+1 until end of turn.
#[test]
fn augmenting_automaton_pumps() {
    let s = Scenario::new()
        .battlefield(P0, &[AUGMENTING_AUTOMATON])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let id = s.find_on_battlefield(P0, &AUGMENTING_AUTOMATON).unwrap();
    let s = use_ability(&s, &AUGMENTING_AUTOMATON, "+1/+1", vec![]);
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
}

/// Barricade Breaker: improvise; attacks each combat if able.
#[test]
fn barricade_breaker_must_attack_and_improvises() {
    let s = Scenario::new()
        .hand(P0, &[BARRICADE_BREAKER])
        .battlefield(P0, &[SOL_RING, ARCANE_SIGNET, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let ids: Vec<ObjectId> = [&SOL_RING, &ARCANE_SIGNET, &ORNITHOPTER]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let improvised = cast(
        &s,
        P0,
        &BARRICADE_BREAKER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Improvise(ids)],
            ..Payment::from_pool()
        },
    );
    assert!(
        !improvised.stack.is_empty(),
        "{{7}} paid by 3 artifacts and 4 mana"
    );
    let on_board = Scenario::new()
        .battlefield(P0, &[BARRICADE_BREAKER])
        .build();
    let on_board = advance_until(&on_board, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let declined = apply(
        &on_board,
        GameAction::declare_attackers(P0, vec![]).build(),
        &ApplyFlags::NONE,
    );
    assert!(declined.is_err(), "it must attack");
}

/// Cogwork Assembler: {7}: a hasty copy of target artifact, exiled at the
/// next end step.
#[test]
fn cogwork_assembler_copies_an_artifact() {
    let s = Scenario::new()
        .battlefield(P0, &[COGWORK_ASSEMBLER, SOL_RING])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let s = use_ability(
        &s,
        &COGWORK_ASSEMBLER,
        "Create a token",
        vec![Target::Object(ring)],
    );
    assert_eq!(s.find_all_on_battlefield(P0, &SOL_RING).len(), 2);
    let later = settle(&advance_until(&s, |s| {
        s.turn.step == Step::End && !s.stack.is_empty()
    }));
    assert_eq!(later.find_all_on_battlefield(P0, &SOL_RING).len(), 1);
}

/// Crackdown Construct: +1/+1 whenever you activate a non-mana ability of an
/// artifact or creature.
#[test]
fn crackdown_construct_grows_on_activations() {
    let s = Scenario::new()
        .battlefield(P0, &[CRACKDOWN_CONSTRUCT, AUGMENTING_AUTOMATON, SOL_RING])
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let construct = s.find_on_battlefield(P0, &CRACKDOWN_CONSTRUCT).unwrap();
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let mana = activate_for_mana(&s, P0, ring, 0, Payment::default(), ManaType::Colorless).unwrap();
    assert_eq!(pt(&mana, construct), (Some(2), Some(2)), "a mana ability");
    let s = use_ability(&s, &AUGMENTING_AUTOMATON, "+1/+1", vec![]);
    assert_eq!(pt(&s, construct), (Some(3), Some(3)));
}

/// Filigree Crawler: a Thopter when it dies.
#[test]
fn filigree_crawler_leaves_a_thopter() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[FILIGREE_CRAWLER])
        .mana(P0, ManaType::Red, 1)
        .build();
    let crawler = s.find_on_battlefield(P0, &FILIGREE_CRAWLER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(crawler)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Thopter Token"), 1);
}

/// Foundry Assembler: a 3/3 with improvise.
#[test]
fn foundry_assembler_improvises() {
    let s = Scenario::new()
        .hand(P0, &[FOUNDRY_ASSEMBLER])
        .battlefield(P0, &[SOL_RING, ARCANE_SIGNET, ORNITHOPTER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let ids: Vec<ObjectId> = [&SOL_RING, &ARCANE_SIGNET, &ORNITHOPTER]
        .iter()
        .map(|c| s.find_on_battlefield(P0, c).unwrap())
        .collect();
    let cast_it = cast(
        &s,
        P0,
        &FOUNDRY_ASSEMBLER,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Improvise(ids)],
            ..Payment::from_pool()
        },
    );
    assert!(!cast_it.stack.is_empty());
}

/// Hope of Ghirapur: sacrifice it so the player it dealt combat damage this
/// turn can't cast noncreature spells until your next turn.
#[test]
fn hope_of_ghirapur_shuts_off_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[HOPE_OF_GHIRAPUR])
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 1)
        .build();
    let hope = s.find_on_battlefield(P0, &HOPE_OF_GHIRAPUR).unwrap();
    assert!(s.has_keyword(hope, Keyword::Flying));
    let s = hit_unblocked(&s, hope);
    let s = Scenario::new()
        .mana(P0, ManaType::Red, 1)
        .mana(P1, ManaType::Red, 1)
        .add_to(&s);
    assert_eq!(s.player(P1).life, 19);
    let i = ability_index(&s, hope, "Sacrifice Hope");
    let s = settle(
        &activate(
            &s,
            P0,
            hope,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P0, &HOPE_OF_GHIRAPUR).is_none());
    let bolt = s.find_in_hand(P1, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P1, bolt)
                .targets(vec![Target::Player(P0)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "no noncreature spells"
    );
    let own = s.find_in_hand(P0, &LIGHTNING_BOLT).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, own)
                .targets(vec![Target::Player(P1)])
                .payment(Payment::from_pool())
                .build(),
            &ApplyFlags::NONE
        )
        .is_ok(),
        "you can still cast noncreature spells"
    );
}

/// Merchant's Dockhand: tap X artifacts, look at the top X, take one.
#[test]
fn merchants_dockhand_digs() {
    let s = Scenario::new()
        .battlefield(P0, &[MERCHANTS_DOCKHAND, SOL_RING, ARCANE_SIGNET])
        .library(P0, &[ISLAND, FOREST, GRIZZLY_BEARS, PLAINS])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let dockhand = s.find_on_battlefield(P0, &MERCHANTS_DOCKHAND).unwrap();
    let i = ability_index(&s, dockhand, "Look at the top");
    let ring = s.find_on_battlefield(P0, &SOL_RING).unwrap();
    let signet = s.find_on_battlefield(P0, &ARCANE_SIGNET).unwrap();
    let paid = Payment {
        additional: vec![AdditionalCost::Tap(vec![ring, signet])],
        ..Payment::from_pool()
    };
    let s = settle(
        &apply(
            &s,
            GameAction::activate(P0, dockhand, i)
                .payment(paid)
                .x(2)
                .build(),
            &ApplyFlags::NONE,
        )
        .unwrap(),
    );
    assert!(s.pending.is_some(), "choose one of the top two");
}

/// Metallic Mimic: the chosen type in addition; other creatures of it enter
/// with an additional +1/+1 counter.
#[test]
fn metallic_mimic_adds_counters() {
    let s = Scenario::new()
        .hand(P0, &[METALLIC_MIMIC, BEAR_CUB, HILL_GIANT])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Green, 2)
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &METALLIC_MIMIC, vec![], Payment::from_pool()));
    let mimic = enter_choice_for(&s, &METALLIC_MIMIC);
    let s = name(&s, P0, "Bear");
    assert!(s.characteristics(mimic).unwrap().has_subtype("Bear"));
    let s = resolve_top(&cast(&s, P0, &BEAR_CUB, vec![], Payment::from_pool()));
    let cub = s.find_on_battlefield(P0, &BEAR_CUB).unwrap();
    assert_eq!(
        s.object(cub).unwrap().counter(&CounterKind::PlusOnePlusOne),
        1
    );
    let s = resolve_top(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(
        s.object(giant)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        0
    );
}

/// Night Market Guard: can block an additional creature each combat.
#[test]
fn night_market_guard_blocks_two() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[NIGHT_MARKET_GUARD])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let guard = s.find_on_battlefield(P0, &NIGHT_MARKET_GUARD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = advance_until(&attack(&s, P1, &[bears, giant], P0), |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let both = apply(
        &s,
        GameAction::declare_blockers(
            P0,
            vec![
                BlockDeclaration {
                    blocker: guard,
                    attacker: bears,
                },
                BlockDeclaration {
                    blocker: guard,
                    attacker: giant,
                },
            ],
        )
        .build(),
        &ApplyFlags::NONE,
    );
    assert!(both.is_ok());
}

/// Prizefighter Construct: a 6/2 body.
#[test]
fn prizefighter_construct_is_a_six_two() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIZEFIGHTER_CONSTRUCT])
        .build();
    let id = s.find_on_battlefield(P0, &PRIZEFIGHTER_CONSTRUCT).unwrap();
    assert_eq!(pt(&s, id), (Some(6), Some(2)));
}

/// Scrap Trawler: when it dies, return an artifact card from your graveyard
/// with lesser mana value.
#[test]
fn scrap_trawler_recovers_cheaper_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[SCRAP_TRAWLER])
        .graveyard(P0, &[SOL_RING, MOBILE_GARRISON])
        .mana(P0, ManaType::Red, 1)
        .build();
    let trawler = s.find_on_battlefield(P0, &SCRAP_TRAWLER).unwrap();
    let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(trawler)],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, vec![Target::Object(ring)]);
    assert!(s.find_in_hand(P0, &SOL_RING).is_some());
    assert!(
        s.find_in_hand(P0, &MOBILE_GARRISON).is_none(),
        "mana value 3 isn't less than 3"
    );
}

/// Scrap Trawler: another artifact you control going to a graveyard also
/// triggers it, relative to that artifact's mana value.
#[test]
fn scrap_trawler_triggers_for_other_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SCRAP_TRAWLER, IMPLEMENT_OF_EXAMINATION])
        .graveyard(P0, &[SOL_RING, ARCANE_SIGNET])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = use_ability(&s, &IMPLEMENT_OF_EXAMINATION, "Draw a card", vec![]);
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        let ring = s.find_in_graveyard(P0, &SOL_RING).unwrap();
        target_trigger(&s, vec![Target::Object(ring)])
    } else {
        settle(&s)
    };
    assert!(
        s.find_in_hand(P0, &SOL_RING).is_some() || s.find_in_hand(P0, &ARCANE_SIGNET).is_some()
    );
}

/// Treasure Keeper: when it dies, reveal until a nonland card with mana value
/// 3 or less and you may cast it free; the rest go to the bottom.
#[test]
fn treasure_keeper_casts_a_free_spell() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield(P0, &[TREASURE_KEEPER])
        .library(P0, &[ISLAND, HILL_GIANT, GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Red, 1)
        .build();
    let keeper = s.find_on_battlefield(P0, &TREASURE_KEEPER).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(keeper)],
        Payment::from_pool(),
    ));
    assert!(s.pending.is_some(), "may cast the revealed card");
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let cast_it = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(cast_it.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert_eq!(cast_it.player(P0).library.len(), 3);
    let declined = option(&s, P0, 0);
    assert!(declined.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let last = declined
        .object(*declined.player(P0).library.last().unwrap())
        .unwrap();
    assert!(["Island", "Hill Giant", "Grizzly Bears", "Forest"].contains(&last.card.name.as_str()));
}

/// Verdant Automaton: {3}{G}: a +1/+1 counter on it.
#[test]
fn verdant_automaton_grows() {
    let s = Scenario::new()
        .battlefield(P0, &[VERDANT_AUTOMATON])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let id = s.find_on_battlefield(P0, &VERDANT_AUTOMATON).unwrap();
    let s = use_ability(&s, &VERDANT_AUTOMATON, "+1/+1 counter", vec![]);
    assert_eq!(pt(&s, id), (Some(2), Some(3)));
}

/// Walking Ballista: enters with X counters; {4}: another; remove one: 1
/// damage.
#[test]
fn walking_ballista_shoots() {
    let s = Scenario::new()
        .hand(P0, &[WALKING_BALLISTA])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let s = settle(&resolve_top(&cast_x(
        &s,
        P0,
        &WALKING_BALLISTA,
        vec![],
        2,
        Payment::from_pool(),
    )));
    let id = s.find_on_battlefield(P0, &WALKING_BALLISTA).unwrap();
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
    let s = use_ability(
        &s,
        &WALKING_BALLISTA,
        "Remove a +1/+1",
        vec![Target::Player(P1)],
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(pt(&s, id), (Some(1), Some(1)));
    let s = Scenario::new()
        .battlefield(P0, &[WALKING_BALLISTA])
        .counters(P0, &WALKING_BALLISTA, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let id = s.find_on_battlefield(P0, &WALKING_BALLISTA).unwrap();
    let s = use_ability(&s, &WALKING_BALLISTA, "{4}:", vec![]);
    assert_eq!(pt(&s, id), (Some(2), Some(2)));
}

/// Watchful Automaton: {2}{U}: scry 1.
#[test]
fn watchful_automaton_scries() {
    let s = Scenario::new()
        .battlefield(P0, &[WATCHFUL_AUTOMATON])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = use_ability(&s, &WATCHFUL_AUTOMATON, "Scry 1", vec![]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    ));
}

/// Welder Automaton: {3}{R}: 1 damage to each opponent.
#[test]
fn welder_automaton_pings() {
    let s = Scenario::new()
        .battlefield(P0, &[WELDER_AUTOMATON])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = use_ability(&s, &WELDER_AUTOMATON, "1 damage to each opponent", vec![]);
    assert_eq!(s.player(P1).life, 19);
}

/// Tezzeret's Simulacrum: {T}: the opponent loses 1 life, or 3 with a
/// Tezzeret planeswalker.
#[test]
fn tezzerets_simulacrum_drains() {
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERETS_SIMULACRUM])
        .build();
    let one = use_ability(
        &s,
        &TEZZERETS_SIMULACRUM,
        "loses 1 life",
        vec![Target::Player(P1)],
    );
    assert_eq!(one.player(P1).life, 19);
    let s = Scenario::new()
        .battlefield(P0, &[TEZZERETS_SIMULACRUM, TEZZERET_THE_SCHEMER])
        .build();
    let three = use_ability(
        &s,
        &TEZZERETS_SIMULACRUM,
        "loses 1 life",
        vec![Target::Player(P1)],
    );
    assert_eq!(three.player(P1).life, 17);
}

/// Reservoir Walker: gain 3 life and get {E}{E}{E} when it enters.
#[test]
fn reservoir_walker_gains_life_and_energy() {
    let s = Scenario::new()
        .hand(P0, &[RESERVOIR_WALKER])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &RESERVOIR_WALKER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!((s.player(P0).life, s.player(P0).energy()), (23, 3));
}

// ----- Artifacts ----------------------------------------------------------------------

/// The Implements: sacrifice for an effect; draw a card when put into a
/// graveyard from the battlefield.
#[test]
fn implement_of_combustion_pings_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPLEMENT_OF_COMBUSTION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = use_ability(
        &s,
        &IMPLEMENT_OF_COMBUSTION,
        "1 damage",
        vec![Target::Player(P1)],
    );
    assert_eq!(s.player(P1).life, 19);
    assert_eq!(s.player(P0).hand.len(), 1);
}

#[test]
fn implement_of_examination_draws_twice() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPLEMENT_OF_EXAMINATION])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let s = use_ability(&s, &IMPLEMENT_OF_EXAMINATION, "Draw a card", vec![]);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn implement_of_ferocity_adds_a_counter_at_sorcery_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPLEMENT_OF_FEROCITY, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let done = use_ability(
        &s,
        &IMPLEMENT_OF_FEROCITY,
        "+1/+1 counter",
        vec![Target::Object(bears)],
    );
    assert_eq!(
        done.object(bears)
            .unwrap()
            .counter(&CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(done.player(P0).hand.len(), 1);
    let combat = advance_until(&s, |s| s.turn.step == Step::BeginningOfCombat);
    let id = combat
        .find_on_battlefield(P0, &IMPLEMENT_OF_FEROCITY)
        .unwrap();
    let i = ability_index(&combat, id, "+1/+1 counter");
    assert!(
        activate(
            &combat,
            P0,
            id,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "sorcery speed only"
    );
}

#[test]
fn implement_of_improvement_gains_life() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPLEMENT_OF_IMPROVEMENT])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = use_ability(&s, &IMPLEMENT_OF_IMPROVEMENT, "You gain 2 life", vec![]);
    assert_eq!((s.player(P0).life, s.player(P0).hand.len()), (22, 1));
}

#[test]
fn implement_of_malice_makes_a_player_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[IMPLEMENT_OF_MALICE])
        .hand(P1, &[ISLAND])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = use_ability(
        &s,
        &IMPLEMENT_OF_MALICE,
        "discards a card",
        vec![Target::Player(P1)],
    );
    assert!(s.player(P1).hand.is_empty());
    assert_eq!(s.player(P0).hand.len(), 1);
}

/// Inspiring Statuary: nonartifact spells you cast have improvise.
#[test]
fn inspiring_statuary_gives_improvise() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS, SOL_RING])
        .battlefield(P0, &[INSPIRING_STATUARY, ARCANE_SIGNET, ORNITHOPTER])
        .mana(P0, ManaType::Green, 1)
        .build();
    let signet = s.find_on_battlefield(P0, &ARCANE_SIGNET).unwrap();
    let improvise = |card: &OracleId| {
        apply(
            &s,
            GameAction::cast(P0, s.find_in_hand(P0, card).unwrap())
                .payment(Payment {
                    additional: vec![AdditionalCost::Improvise(vec![signet])],
                    ..Payment::from_pool()
                })
                .build(),
            &ApplyFlags::NONE,
        )
    };
    assert!(improvise(&GRIZZLY_BEARS).is_ok());
    assert!(
        improvise(&SOL_RING).is_err(),
        "artifact spells don't get it"
    );
}

/// Lifecrafter's Bestiary: scry 1 at your upkeep; pay {G} to draw when you
/// cast a creature spell.
#[test]
fn lifecrafters_bestiary_scries_and_draws() {
    let s = Scenario::new()
        .hand(P0, &[GRIZZLY_BEARS])
        .battlefield(P0, &[LIFECRAFTERS_BESTIARY])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Green, 3)
        .build();
    let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert!(!s.stack.is_empty());
    let s = resolve_top(&s);
    assert!(s.pending.is_some());
    let paid = pay(&s, P0, Some(Payment::from_pool()));
    assert_eq!(paid.player(P0).hand.len(), 1);
}

/// Pacification Array: {2}, {T}: tap target artifact or creature.
#[test]
fn pacification_array_taps_things() {
    let s = Scenario::new()
        .battlefield(P0, &[PACIFICATION_ARRAY])
        .battlefield(P1, &[HILL_GIANT, SOL_RING])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = use_ability(
        &s,
        &PACIFICATION_ARRAY,
        "Tap target",
        vec![Target::Object(giant)],
    );
    assert!(s.object(giant).unwrap().tapped);
}

/// Paradox Engine: whenever you cast a spell, untap all nonland permanents
/// you control.
#[test]
fn paradox_engine_untaps_nonlands() {
    let s = Scenario::new()
        .hand(P0, &[LIGHTNING_BOLT])
        .battlefield_tapped(P0, &[PARADOX_ENGINE, GRIZZLY_BEARS])
        .battlefield_tapped(P0, &[ISLAND])
        .mana(P0, ManaType::Red, 1)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let island = s.find_on_battlefield(P0, &ISLAND).unwrap();
    assert!(!s.object(bears).unwrap().tapped);
    assert!(s.object(island).unwrap().tapped, "lands stay tapped");
}

/// Planar Bridge: {8}, {T}: search for a permanent card and put it onto the
/// battlefield.
#[test]
fn planar_bridge_fetches_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[PLANAR_BRIDGE])
        .library(P0, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 8)
        .build();
    let s = use_ability(&s, &PLANAR_BRIDGE, "Search your library", vec![]);
    let bears = find_in_library(&s, P0, &GRIZZLY_BEARS).unwrap();
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![bears])
    } else {
        s
    };
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Renegade Map: enters tapped; {T}, sacrifice: a basic land to hand.
#[test]
fn renegade_map_fetches_a_basic_land() {
    let s = Scenario::new()
        .hand(P0, &[RENEGADE_MAP])
        .library(P0, &[LIGHTNING_BOLT, ISLAND])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &RENEGADE_MAP,
        vec![],
        Payment::from_pool(),
    )));
    let map = s.find_on_battlefield(P0, &RENEGADE_MAP).unwrap();
    assert!(s.object(map).unwrap().tapped);
    let mut untapped = s.clone();
    untapped.object_mut(map).unwrap().tapped = false;
    let s = use_ability(&untapped, &RENEGADE_MAP, "Search your library", vec![]);
    let island = find_in_library(&s, P0, &ISLAND);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![island.unwrap()])
    } else {
        s
    };
    assert!(s.find_in_hand(P0, &ISLAND).is_some());
}

/// Servo Schematic: a Servo when it enters and when it goes to a graveyard.
#[test]
fn servo_schematic_makes_servos() {
    let s = Scenario::new()
        .hand(P0, &[SERVO_SCHEMATIC, SHATTER])
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SERVO_SCHEMATIC,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(named(&s, P0, "Servo Token"), 1);
    let schematic = s.find_on_battlefield(P0, &SERVO_SCHEMATIC).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &SHATTER,
        vec![Target::Object(schematic)],
        Payment::from_pool(),
    ));
    assert_eq!(named(&s, P0, "Servo Token"), 2);
}

/// Universal Solvent: {7}, {T}, sacrifice: destroy target permanent.
#[test]
fn universal_solvent_destroys_a_permanent() {
    let s = Scenario::new()
        .battlefield(P0, &[UNIVERSAL_SOLVENT])
        .battlefield(P1, &[ISLAND])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let island = s.find_on_battlefield(P1, &ISLAND).unwrap();
    let s = use_ability(
        &s,
        &UNIVERSAL_SOLVENT,
        "Destroy target permanent",
        vec![Target::Object(island)],
    );
    assert!(s.find_on_battlefield(P1, &ISLAND).is_none());
    assert!(s.find_on_battlefield(P0, &UNIVERSAL_SOLVENT).is_none());
}

/// Consulate Turret: {T}: {E}; {T}, pay {E}{E}{E}: 2 damage to target player
/// or planeswalker.
#[test]
fn consulate_turret_shoots_players() {
    let s = Scenario::new().battlefield(P0, &[CONSULATE_TURRET]).build();
    let charged = use_ability(&s, &CONSULATE_TURRET, "You get", vec![]);
    assert_eq!(charged.player(P0).energy(), 1);
    let shot = use_ability(
        &with_energy(s, 3),
        &CONSULATE_TURRET,
        "2 damage",
        vec![Target::Player(P1)],
    );
    assert_eq!((shot.player(P1).life, shot.player(P0).energy()), (18, 0));
}

/// Gonti's Aether Heart: two {E} when it or another artifact you control
/// enters; pay eight {E} and exile it for an extra turn.
#[test]
fn gontis_aether_heart_gets_energy_and_takes_an_extra_turn() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .battlefield(P0, &[GONTIS_AETHER_HEART])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 8])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &SOL_RING,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 2);
    let full = with_energy(s, 8);
    let s = use_ability(&full, &GONTIS_AETHER_HEART, "Take an extra turn", vec![]);
    assert!(s.find_on_battlefield(P0, &GONTIS_AETHER_HEART).is_none());
    assert_eq!(s.player(P0).energy(), 0);
    let next = advance_until(&s, |s| s.turn.number >= 2);
    assert_eq!(next.turn.active_player, P0, "an extra turn after this one");
}

/// Spire of Industry: {C}, or any colour for 1 life with an artifact.
#[test]
fn spire_of_industry_needs_an_artifact_for_colors() {
    let with = Scenario::new()
        .battlefield(P0, &[SPIRE_OF_INDUSTRY, SOL_RING])
        .build();
    let spire = with.find_on_battlefield(P0, &SPIRE_OF_INDUSTRY).unwrap();
    let green =
        activate_for_mana(&with, P0, spire, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(green.player(P0).life, 19);
    let without = Scenario::new()
        .battlefield(P0, &[SPIRE_OF_INDUSTRY])
        .build();
    let spire = without.find_on_battlefield(P0, &SPIRE_OF_INDUSTRY).unwrap();
    assert!(
        activate_for_mana(&without, P0, spire, 1, Payment::default(), ManaType::Green).is_err()
    );
    assert!(
        activate_for_mana(
            &without,
            P0,
            spire,
            0,
            Payment::default(),
            ManaType::Colorless
        )
        .is_ok()
    );
}

/// Daredevil Dragster: after attacking, a velocity counter; at two it is
/// sacrificed and you draw two cards.
#[test]
fn daredevil_dragster_burns_out() {
    let velocity = CounterKind::Named("velocity".into());
    let position = |counters: u32| {
        let mut sc = Scenario::new()
            .battlefield(P0, &[DAREDEVIL_DRAGSTER, GRIZZLY_BEARS])
            .unknown_library(P0, 4);
        if counters > 0 {
            sc = sc.counters(
                P0,
                &DAREDEVIL_DRAGSTER,
                CounterKind::Named("velocity".into()),
                counters,
            );
        }
        sc.build()
    };
    let attack_through_combat = |s: &GameState| {
        let dragster = s.find_on_battlefield(P0, &DAREDEVIL_DRAGSTER).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        let s = crew_and_attack(s, dragster, &[bears]);
        let s = advance_until(&s, |s| {
            s.turn.step == Step::EndOfCombat && !s.stack.is_empty()
        });
        settle(&s)
    };
    let s = attack_through_combat(&position(0));
    let dragster = s.find_on_battlefield(P0, &DAREDEVIL_DRAGSTER).unwrap();
    assert_eq!(s.object(dragster).unwrap().counter(&velocity), 1);
    assert_eq!(s.player(P0).hand.len(), 0);
    let s = attack_through_combat(&position(1));
    assert!(
        s.find_on_battlefield(P0, &DAREDEVIL_DRAGSTER).is_none(),
        "sacrificed"
    );
    assert_eq!(s.player(P0).hand.len(), 2);
    // A Vehicle that didn't attack or block gets no counter.
    let idle = settle(&advance_until(&position(0), |s| {
        s.turn.step == Step::EndOfCombat
    }));
    let dragster = idle.find_on_battlefield(P0, &DAREDEVIL_DRAGSTER).unwrap();
    assert_eq!(idle.object(dragster).unwrap().counter(&velocity), 0);
}
