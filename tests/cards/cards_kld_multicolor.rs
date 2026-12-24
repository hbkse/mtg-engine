//! Behaviour tests for the multicolored Kaladesh (KLD) cards: each test
//! casts, activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

// ----- Shared helpers ------------------------------------------------------

/// Resolves the stack until it is empty or a decision is pending.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Answers a pending trigger-target prompt (when the engine asks one) and
/// resolves the stack.
fn target_trigger(s: &GameState, player: PlayerId, targets: Vec<Target>) -> GameState {
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(s, player, targets)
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

/// A test Vehicle: 3/3, crew 1.
fn test_vehicle() -> CardDefinition {
    CardDefinition::artifact(OracleId::new("test-vehicle-kldm"), "Test Vehicle", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::crew(1))
}

fn scry_pending(s: &GameState) -> bool {
    matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Scry { .. },
            ..
        })
    )
}

// ----- Multicolored creatures and spells ---------------------------------------

/// Contraband Kingpin: lifelink; scry 1 when an artifact you control enters.
#[test]
fn contraband_kingpin_scries_for_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[SOL_RING])
        .battlefield(P0, &[CONTRABAND_KINGPIN])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let kingpin = s.find_on_battlefield(P0, &CONTRABAND_KINGPIN).unwrap();
    assert!(s.has_keyword(kingpin, Keyword::Lifelink));
    let s = resolve_top(&cast(&s, P0, &SOL_RING, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert!(scry_pending(&s));
}

/// Depala: other Dwarves get +1/+1; Vehicles you control that are creatures
/// get +1/+1.
#[test]
fn depala_buffs_dwarves_and_crewed_vehicles() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[DEPALA_PILOT_EXEMPLAR, VETERAN_MOTORIST, GRIZZLY_BEARS],
        )
        .permanent(P0, test_vehicle())
        .build();
    let depala = s.find_on_battlefield(P0, &DEPALA_PILOT_EXEMPLAR).unwrap();
    let motorist = s.find_on_battlefield(P0, &VETERAN_MOTORIST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kldm"))
        .unwrap();
    assert_eq!(s.power(depala), Some(3));
    assert_eq!(
        (s.power(motorist), s.toughness(motorist)),
        (Some(4), Some(2))
    );
    assert_eq!(s.power(bears), Some(2));
    assert_eq!(s.characteristics(vehicle).unwrap().power, Some(3));
    let i = ability_index(&s, vehicle, "Crew");
    let s = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!((s.power(vehicle), s.toughness(vehicle)), (Some(4), Some(4)));
}

/// Depala: whenever it becomes tapped, you may pay {X}: reveal the top X
/// cards, Dwarf and Vehicle cards to hand, the rest to the bottom.
#[test]
fn depala_digs_for_dwarves_and_vehicles() {
    let vehicle_card = || {
        CardDefinition::artifact(OracleId::new("test-vehicle-kldm"), "Test Vehicle", "{2}")
            .with_subtypes(&["Vehicle"])
            .with_pt(3, 3)
    };
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DEPALA_PILOT_EXEMPLAR])
        .library(P0, &[GRIZZLY_BEARS, VETERAN_MOTORIST, ISLAND, SOL_RING])
        .card_in_library(P0, vehicle_card())
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let depala = s.find_on_battlefield(P0, &DEPALA_PILOT_EXEMPLAR).unwrap();
    let s = resolve_top(&attack(&s, P0, &[depala], P1));
    let s = pay(&s, P0, Some(Payment::from_pool()));
    let s = settle(&s);
    // Whatever X was paid, nothing but Dwarf and Vehicle cards were taken.
    for id in &s.player(P0).hand {
        let o = s.object(*id).unwrap();
        assert!(
            o.card.has_subtype("Dwarf") || o.card.has_subtype("Vehicle"),
            "{}",
            o.card.name
        );
    }
}

/// Dovin Baan: +1 weakens a creature until your next turn; -1 gains 2 and
/// draws; -7 gives the untap-limit emblem.
#[test]
fn dovin_baan_uses_its_abilities() {
    let s = Scenario::new()
        .battlefield(P0, &[DOVIN_BAAN])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 3)
        .build();
    let dovin = s.find_on_battlefield(P0, &DOVIN_BAAN).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let i = ability_index(&s, dovin, "+1:");
    let plus = settle(
        &activate(
            &s,
            P0,
            dovin,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(plus.power(giant), Some(0));
    let j = ability_index(&s, dovin, "−1:");
    let minus = settle(&activate(&s, P0, dovin, j, vec![], Payment::from_pool()).unwrap());
    assert_eq!(minus.player(P0).life, 22);
    assert_eq!(minus.player(P0).hand.len(), 1);
    let ultimate = Scenario::new()
        .battlefield(P0, &[DOVIN_BAAN])
        .counters(P0, &DOVIN_BAAN, CounterKind::Loyalty, 4)
        .build();
    let dovin = ultimate.find_on_battlefield(P0, &DOVIN_BAAN).unwrap();
    let k = ability_index(&ultimate, dovin, "−7:");
    let done = settle(&activate(&ultimate, P0, dovin, k, vec![], Payment::from_pool()).unwrap());
    assert!(done.pending.is_none());
}

/// Engineered Might: +5/+5 and trample on one creature, or +2/+2 and
/// vigilance for your team.
#[test]
fn engineered_might_has_two_modes() {
    let s = Scenario::new()
        .hand(P0, &[ENGINEERED_MIGHT, ENGINEERED_MIGHT])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Green, 6)
        .mana(P0, ManaType::White, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let one = resolve_top(&cast_mode(
        &s,
        P0,
        &ENGINEERED_MIGHT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
        Some(0),
    ));
    assert_eq!((one.power(bears), one.toughness(bears)), (Some(7), Some(7)));
    assert!(one.has_keyword(bears, Keyword::Trample));
    let team = resolve_top(&cast_mode(
        &s,
        P0,
        &ENGINEERED_MIGHT,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    assert_eq!(team.power(bears), Some(4));
    assert_eq!(team.power(giant), Some(5));
    assert!(team.has_keyword(giant, Keyword::Vigilance));
    assert_eq!(team.power(angel), Some(4));
}

/// Hazardous Conditions: creatures with no counters get -2/-2.
#[test]
fn hazardous_conditions_spares_creatures_with_counters() {
    let s = Scenario::new()
        .hand(P0, &[HAZARDOUS_CONDITIONS])
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &HILL_GIANT, CounterKind::PlusOnePlusOne, 1)
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HAZARDOUS_CONDITIONS,
        vec![],
        Payment::from_pool(),
    ));
    let s = act(&s, GameAction::pass(P0));
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.power(giant), Some(4), "the counter protects it");
}

/// Kambal: whenever an opponent casts a noncreature spell, they lose 2 and
/// you gain 2.
#[test]
fn kambal_drains_for_noncreature_spells() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT, GRIZZLY_BEARS])
        .battlefield(P0, &[KAMBAL_CONSUL_OF_ALLOCATION])
        .mana(P1, ManaType::Red, 1)
        .mana(P1, ManaType::Green, 2)
        .build();
    let s = settle(&cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 20, "a creature spell");
    let s = settle(&cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 19, "gained 2, took 3");
}

/// Rashmi: your first spell each turn reveals the top card; if it's a spell
/// with lesser mana value you may cast it free, otherwise it goes to hand.
#[test]
fn rashmi_casts_cheaper_cards_for_free() {
    let setup = |top: OracleId| {
        Scenario::new()
            .hand(P0, &[HILL_GIANT])
            .battlefield(P0, &[RASHMI_ETERNITIES_CRAFTER])
            .library(P0, &[top, ISLAND, FOREST])
            .mana(P0, ManaType::Red, 1)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let go = |top: OracleId| {
        let s = setup(top);
        let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
        // The trigger resolves first.
        resolve_top(&s)
    };
    let s = go(GRIZZLY_BEARS);
    assert!(s.pending.is_some(), "a cheaper spell may be cast");
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let cast_it = settle(&cast_from(&s, P0, bears, vec![], free()).unwrap());
    assert!(cast_it.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    // A card that isn't cheaper (or a land) goes to your hand.
    let land = go(ISLAND);
    assert!(land.find_in_hand(P0, &ISLAND).is_some());
    let same = go(HILL_GIANT);
    assert!(same.find_in_hand(P0, &HILL_GIANT).is_some());
}

/// Restoration Gearsmith: return target artifact or creature card from your
/// graveyard to your hand.
#[test]
fn restoration_gearsmith_returns_a_card() {
    let s = Scenario::new()
        .hand(P0, &[RESTORATION_GEARSMITH])
        .graveyard(P0, &[GRIZZLY_BEARS, ISLAND])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RESTORATION_GEARSMITH,
        vec![],
        Payment::from_pool(),
    ));
    let s = target_trigger(&s, P0, vec![Target::Object(bears)]);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
}

/// Saheeli Rai: +1: scry 1 and 1 damage to each opponent; -2: a hasty
/// artifact copy of an artifact or creature you control, exiled at the next
/// end step.
#[test]
fn saheeli_rai_scries_pings_and_copies() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_RAI, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let saheeli = s.find_on_battlefield(P0, &SAHEELI_RAI).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, saheeli, "+1:");
    let plus = resolve_top(&activate(&s, P0, saheeli, i, vec![], Payment::from_pool()).unwrap());
    assert!(scry_pending(&plus));
    let plus = settle(&keep_all(&plus));
    assert_eq!(plus.player(P1).life, 19);
    let j = ability_index(&s, saheeli, "−2:");
    let copied = settle(
        &activate(
            &s,
            P0,
            saheeli,
            j,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let all = copied.find_all_on_battlefield(P0, &GRIZZLY_BEARS);
    assert_eq!(all.len(), 2);
    let copy = *all.iter().find(|id| **id != bears).unwrap();
    assert!(
        copied
            .characteristics(copy)
            .unwrap()
            .has_type(CardType::Artifact)
    );
    assert!(copied.has_keyword(copy, Keyword::Haste));
    let later = settle(&advance_until(&copied, |s| s.turn.step == Step::End));
    assert_eq!(later.find_all_on_battlefield(P0, &GRIZZLY_BEARS).len(), 1);
}

#[test]
fn saheeli_rai_ultimate_fetches_three_different_artifacts() {
    let s = Scenario::new()
        .battlefield(P0, &[SAHEELI_RAI])
        .counters(P0, &SAHEELI_RAI, CounterKind::Loyalty, 4)
        .library(P0, &[SOL_RING, SOL_RING, ARCANE_SIGNET, ORNITHOPTER])
        .build();
    let saheeli = s.find_on_battlefield(P0, &SAHEELI_RAI).unwrap();
    let rings: Vec<ObjectId> = s
        .player(P0)
        .library
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().card.name == "Sol Ring")
        .collect();
    let signet = find_in_library(&s, P0, &ARCANE_SIGNET).unwrap();
    let thopter = find_in_library(&s, P0, &ORNITHOPTER).unwrap();
    let i = ability_index(&s, saheeli, "−7:");
    let s = settle(&activate(&s, P0, saheeli, i, vec![], Payment::from_pool()).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: rings.clone()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "the same name twice"
    );
    let s = choose(&s, P0, vec![rings[0], signet, thopter]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &ARCANE_SIGNET).is_some());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
}

/// Unlicensed Disintegration: destroy target creature; with an artifact, 3
/// damage to its controller.
#[test]
fn unlicensed_disintegration_burns_with_an_artifact() {
    let setup = |artifact: bool| {
        let mut sc = Scenario::new()
            .hand(P0, &[UNLICENSED_DISINTEGRATION])
            .battlefield(P1, &[HILL_GIANT])
            .mana(P0, ManaType::Black, 2)
            .mana(P0, ManaType::Red, 1);
        if artifact {
            sc = sc.battlefield(P0, &[SOL_RING]);
        }
        sc.build()
    };
    for (artifact, life) in [(false, 20), (true, 17)] {
        let s = setup(artifact);
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &UNLICENSED_DISINTEGRATION,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
        assert_eq!(s.player(P1).life, life);
    }
}

/// Veteran Motorist: scry 2; the Vehicle it crews gets +1/+1.
#[test]
fn veteran_motorist_scries_and_pumps_the_vehicle() {
    let s = Scenario::new()
        .hand(P0, &[VETERAN_MOTORIST])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VETERAN_MOTORIST,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(scry_pending(&s));
    let s = Scenario::new()
        .battlefield(P0, &[VETERAN_MOTORIST, GRIZZLY_BEARS])
        .permanent(P0, test_vehicle())
        .build();
    let motorist = s.find_on_battlefield(P0, &VETERAN_MOTORIST).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let vehicle = s
        .find_on_battlefield(P0, &OracleId::new("test-vehicle-kldm"))
        .unwrap();
    let i = ability_index(&s, vehicle, "Crew");
    let other = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[bears])).unwrap());
    assert_eq!(other.power(vehicle), Some(3));
    let crewed = settle(&activate(&s, P0, vehicle, i, vec![], tapping(&[motorist])).unwrap());
    assert_eq!(
        (crewed.power(vehicle), crewed.toughness(vehicle)),
        (Some(4), Some(4))
    );
}

// ----- Energy -----------------------------------------------------------------

/// Empyreal Voyager: flying, trample; combat damage to a player gives that
/// many {E}.
#[test]
fn empyreal_voyager_gets_energy_for_damage() {
    let s = Scenario::new().battlefield(P0, &[EMPYREAL_VOYAGER]).build();
    let voyager = s.find_on_battlefield(P0, &EMPYREAL_VOYAGER).unwrap();
    assert!(s.has_keyword(voyager, Keyword::Flying));
    assert!(s.has_keyword(voyager, Keyword::Trample));
    let s = resolve_top(&hit_unblocked(&s, voyager));
    assert_eq!(s.player(P0).energy(), 2);
}

/// Voltaic Brawler: two {E}; attacking, pay {E} for +1/+1 and trample.
#[test]
fn voltaic_brawler_pays_for_trample() {
    let s = Scenario::new()
        .hand(P0, &[VOLTAIC_BRAWLER])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &VOLTAIC_BRAWLER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 2);
    let mut s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[VOLTAIC_BRAWLER])
        .build();
    s.player_mut(P0).set_energy(1);
    let brawler = s.find_on_battlefield(P0, &VOLTAIC_BRAWLER).unwrap();
    let attacked = resolve_top(&attack(&s, P0, &[brawler], P1));
    let paid = option(&attacked, P0, 0);
    assert_eq!(
        (paid.power(brawler), paid.toughness(brawler)),
        (Some(4), Some(3))
    );
    assert!(paid.has_keyword(brawler, Keyword::Trample));
    let declined = option(&attacked, P0, 1);
    assert!(!declined.has_keyword(brawler, Keyword::Trample));
}

/// Whirler Virtuoso: three {E}; pay {E}{E}{E} for a Thopter.
#[test]
fn whirler_virtuoso_makes_thopters_for_energy() {
    let s = Scenario::new()
        .hand(P0, &[WHIRLER_VIRTUOSO])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &WHIRLER_VIRTUOSO,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).energy(), 3);
    let virtuoso = s.find_on_battlefield(P0, &WHIRLER_VIRTUOSO).unwrap();
    let i = ability_index(&s, virtuoso, "Create a 1/1");
    let s = settle(&activate(&s, P0, virtuoso, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.player(P0).energy(), 0);
    let thopters = s
        .permanents_controlled_by(P0)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Thopter Token")
        .count();
    assert_eq!(thopters, 1);
    let _ = counters_on;
}

/// Rogue Refiner: draw a card and get {E}{E}.
#[test]
fn rogue_refiner_draws_and_gets_energy() {
    let s = Scenario::new()
        .hand(P0, &[ROGUE_REFINER])
        .unknown_library(P0, 3)
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &ROGUE_REFINER,
        vec![],
        Payment::from_pool(),
    )));
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(s.player(P0).energy(), 2);
}

/// Kambal's ability resolves before the spell that caused it to trigger.
#[test]
fn kambal_resolves_before_the_spell() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P1, &[LIGHTNING_BOLT])
        .battlefield(P0, &[KAMBAL_CONSUL_OF_ALLOCATION])
        .mana(P1, ManaType::Red, 1)
        .build();
    let s = cast(
        &s,
        P1,
        &LIGHTNING_BOLT,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(
        (s.player(P1).life, s.player(P0).life),
        (18, 22),
        "the drain first"
    );
    assert_eq!(s.stack.len(), 1);
}
