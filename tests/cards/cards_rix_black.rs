//! Rivals of Ixalan (RIX): black cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Passes until the stack is empty (or a decision is pending).
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

fn refused_targets(s: &GameState, t: Target) -> bool {
    apply(
        s,
        GameAction::ChooseTargets {
            player: P0,
            targets: vec![t],
        },
        &ApplyFlags::NONE,
    )
    .is_err()
}

fn oracle_of(s: &GameState, id: ObjectId) -> Option<OracleId> {
    s.object(id).unwrap().card.oracle_id.clone()
}

fn counters_on(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

// ----- Arterial Flow ------------------------------------------------------

#[test]
fn arterial_flow_discards_two_and_drains_with_a_vampire() {
    for (vampire, drained) in [(true, true), (false, false)] {
        let mut sc = Scenario::new()
            .hand(P0, &[ARTERIAL_FLOW])
            .hand(P1, &[GRIZZLY_BEARS, HILL_GIANT, FOREST])
            .mana(P0, ManaType::Black, 3);
        if vampire {
            sc = sc.battlefield(P0, &[VAMPIRE_REVENANT]);
        }
        let s = sc.build();
        let s = resolve_top(&cast(&s, P0, &ARTERIAL_FLOW, vec![], Payment::from_pool()));
        // The opponent chooses what to discard.
        let bears = s.find_in_hand(P1, &GRIZZLY_BEARS).unwrap();
        let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
        let s = choose(&s, P1, vec![bears, giant]);
        assert_eq!(s.player(P1).hand.len(), 1);
        assert_eq!(s.player(P1).graveyard.len(), 2);
        assert_eq!(s.player(P1).life, if drained { 18 } else { 20 });
        assert_eq!(s.player(P0).life, if drained { 22 } else { 20 });
    }
}

#[test]
fn arterial_flow_drains_even_if_they_cant_discard() {
    let s = Scenario::new()
        .hand(P0, &[ARTERIAL_FLOW])
        .battlefield(P0, &[VAMPIRE_REVENANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &ARTERIAL_FLOW, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(s.player(P0).life, 22);
}

// ----- Canal Monitor / Vampire Revenant -----------------------------------

#[test]
fn canal_monitor_and_vampire_revenant_have_their_printed_numbers() {
    let s = Scenario::new()
        .battlefield(P0, &[CANAL_MONITOR, VAMPIRE_REVENANT])
        .build();
    let monitor = s.find_on_battlefield(P0, &CANAL_MONITOR).unwrap();
    let revenant = s.find_on_battlefield(P0, &VAMPIRE_REVENANT).unwrap();
    assert_eq!((s.power(monitor), s.toughness(monitor)), (Some(5), Some(3)));
    assert_eq!(
        (s.power(revenant), s.toughness(revenant)),
        (Some(3), Some(1))
    );
    assert!(s.has_keyword(revenant, Keyword::Flying));
}

// ----- Champion of Dusk ---------------------------------------------------

#[test]
fn champion_of_dusk_draws_and_loses_life_for_each_vampire() {
    for (others, x) in [(vec![], 1), (vec![VAMPIRE_REVENANT, GRIZZLY_BEARS], 2)] {
        let s = Scenario::new()
            .battlefield(P0, &others)
            .hand(P0, &[CHAMPION_OF_DUSK])
            .unknown_library(P0, 5)
            .mana(P0, ManaType::Black, 5)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &CHAMPION_OF_DUSK,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).hand.len(), x, "draws X");
        assert_eq!(s.player(P0).life, 20 - x as i32);
    }
}

// ----- Dark Inquiry -------------------------------------------------------

#[test]
fn dark_inquiry_takes_a_nonland_card() {
    let s = Scenario::new()
        .hand(P0, &[DARK_INQUIRY])
        .hand(P1, &[FOREST, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let forest = s.find_in_hand(P1, &FOREST).unwrap();
    let giant = s.find_in_hand(P1, &HILL_GIANT).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DARK_INQUIRY,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    // Only one nonland card: if the engine asks, it must not be the land.
    let s = if s.pending.is_some() {
        assert!(
            apply(
                &s,
                GameAction::ChooseObjects {
                    player: P0,
                    objects: vec![forest],
                },
                &ApplyFlags::NONE
            )
            .is_err(),
            "lands can't be chosen"
        );
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    assert!(s.find_in_hand(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_some());
    assert!(s.find_in_hand(P1, &FOREST).is_some());
}

#[test]
fn dark_inquiry_can_target_only_an_opponent() {
    let s = Scenario::new()
        .hand(P0, &[DARK_INQUIRY])
        .mana(P0, ManaType::Black, 3)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &DARK_INQUIRY,
            vec![Target::Player(P0)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Dead Man's Chest ---------------------------------------------------

#[test]
fn dead_mans_chest_exiles_cards_equal_to_power_and_lets_you_cast_them() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT])
        .attached(P0, &DEAD_MANS_CHEST, P1, &HILL_GIANT)
        .library(P1, &[FOREST, GRIZZLY_BEARS, ISLAND, MOUNTAIN, PLAINS])
        .hand(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 2)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let s = settle(&s);
    // Power 3: the top three cards of its owner's library.
    assert_eq!(s.player(P1).library.len(), 2);
    let bears = exiled(&s, &GRIZZLY_BEARS);
    let land = exiled(&s, &FOREST);
    // Spells only, and any type of mana pays.
    assert!(cast_from(&s, P0, land, vec![], Payment::from_pool()).is_err());
    let s = resolve_top(&cast_from(&s, P0, bears, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

#[test]
fn dead_mans_chest_enchants_only_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[DEAD_MANS_CHEST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &DEAD_MANS_CHEST,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

// ----- Dinosaur Hunter ----------------------------------------------------

#[test]
fn dinosaur_hunter_destroys_a_dinosaur_it_damages() {
    for (blocker, dies) in [(SUN_CRESTED_PTERODON, true), (SERRA_ANGEL, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[DINOSAUR_HUNTER])
            .battlefield(P1, std::slice::from_ref(&blocker))
            .build();
        let hunter = s.find_on_battlefield(P0, &DINOSAUR_HUNTER).unwrap();
        let theirs = s.find_on_battlefield(P1, &blocker).unwrap();
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
        });
        let s = act(&attack(&s, P0, &[hunter], P1), GameAction::pass(P0));
        let s = advance_until(&s, |s| {
            matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
        });
        let s = block(&s, P1, theirs, hunter);
        let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
        let alive = s
            .object(theirs)
            .is_some_and(|o| o.zone == Zone::Battlefield);
        assert_eq!(alive, !dies, "{blocker}");
    }
}

// ----- Dire Fleet Poisoner ------------------------------------------------

#[test]
fn dire_fleet_poisoner_buffs_an_attacking_pirate_at_instant_speed() {
    let s = Scenario::new()
        .battlefield(P0, &[FATHOM_FLEET_BOARDER, GRIZZLY_BEARS, SWAMP, SWAMP])
        .hand(P0, &[DIRE_FLEET_POISONER])
        .build();
    let pirate = s.find_on_battlefield(P0, &FATHOM_FLEET_BOARDER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let swamps: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.card.oracle_id.as_ref() == Some(&SWAMP))
        .map(|o| o.id)
        .collect();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareAttackers { .. }))
    });
    let s = attack(&s, P0, &[pirate, bears], P1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DIRE_FLEET_POISONER,
        vec![],
        Payment::tap(&swamps),
    ));
    assert!(refused_targets(&s, Target::Object(bears)), "not a Pirate");
    let poisoner = s.find_on_battlefield(P0, &DIRE_FLEET_POISONER).unwrap();
    assert!(
        refused_targets(&s, Target::Object(poisoner)),
        "not attacking"
    );
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(pirate)]));
    assert_eq!((s.power(pirate), s.toughness(pirate)), (Some(4), Some(4)));
    assert!(s.has_keyword(pirate, Keyword::Deathtouch));
    assert!(s.has_keyword(poisoner, Keyword::Deathtouch));
}

// ----- Dusk Charger -------------------------------------------------------

#[test]
fn dusk_charger_gets_plus_two_with_the_citys_blessing() {
    for (others, blessing) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &[DUSK_CHARGER])
            .battlefield(P0, &vec![SWAMP; others])
            .hand(P0, &[SWAMP])
            .build();
        let me = s.find_on_battlefield(P0, &DUSK_CHARGER).unwrap();
        let s = play_land(&s, P0, &SWAMP);
        let (p, t) = if blessing { (5, 5) } else { (3, 3) };
        assert_eq!((s.power(me), s.toughness(me)), (Some(p), Some(t)));
    }
}

// ----- Dusk Legion Zealot -------------------------------------------------

#[test]
fn dusk_legion_zealot_draws_and_loses_a_life() {
    let s = Scenario::new()
        .hand(P0, &[DUSK_LEGION_ZEALOT])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &DUSK_LEGION_ZEALOT,
        vec![],
        Payment::from_pool(),
    ));
    assert!(s.find_in_hand(P0, &FOREST).is_some());
    assert_eq!(s.player(P0).life, 19);
}

// ----- Fathom Fleet Boarder -----------------------------------------------

#[test]
fn fathom_fleet_boarder_costs_two_life_without_another_pirate() {
    for (others, life) in [(vec![], 18), (vec![DINOSAUR_HUNTER], 20)] {
        let s = Scenario::new()
            .battlefield(P0, &others)
            .hand(P0, &[FATHOM_FLEET_BOARDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = settle(&cast(
            &s,
            P0,
            &FATHOM_FLEET_BOARDER,
            vec![],
            Payment::from_pool(),
        ));
        assert_eq!(s.player(P0).life, life);
    }
}

// ----- Forerunner of the Coalition ----------------------------------------

#[test]
fn forerunner_of_the_coalition_searches_for_a_pirate() {
    let s = Scenario::new()
        .hand(P0, &[FORERUNNER_OF_THE_COALITION])
        .library(P0, &[FOREST, ISLAND, DINOSAUR_HUNTER])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &FORERUNNER_OF_THE_COALITION,
        vec![],
        Payment::from_pool(),
    ));
    let s = option(&resolve_top(&s), P0, 1);
    let hunter = find_in_library(&s, P0, &DINOSAUR_HUNTER).unwrap();
    let s = choose(&s, P0, vec![hunter]);
    let top = s.player(P0).library.first().copied().unwrap();
    assert_eq!(oracle_of(&s, top), Some(DINOSAUR_HUNTER));
    assert_eq!(s.player(P1).life, 20, "it doesn't trigger itself");
}

#[test]
fn forerunner_of_the_coalition_drains_when_another_pirate_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[FORERUNNER_OF_THE_COALITION])
        .hand(P0, &[DINOSAUR_HUNTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(s.stack.is_empty(), "not a Pirate");
    let s = settle(&cast(
        &s,
        P0,
        &DINOSAUR_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 19);
}

#[test]
fn forerunner_of_the_coalition_ignores_an_opponents_pirate() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[FORERUNNER_OF_THE_COALITION])
        .hand(P1, &[DINOSAUR_HUNTER])
        .mana(P1, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P1,
        &DINOSAUR_HUNTER,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Golden Demise ------------------------------------------------------

#[test]
fn golden_demise_hits_everyone_or_only_opponents_with_the_blessing() {
    for (lands, blessing) in [(8, true), (7, false)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![SWAMP; lands])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL])
            .hand(P0, &[GOLDEN_DEMISE])
            .mana(P0, ManaType::Black, 3)
            .build();
        let s = resolve_top(&cast(&s, P0, &GOLDEN_DEMISE, vec![], Payment::from_pool()));
        let s = act(&s, GameAction::pass(P0));
        assert_eq!(s.player(P0).citys_blessing, blessing);
        assert_eq!(
            s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some(),
            blessing,
            "own 2/2"
        );
        assert!(
            s.find_on_battlefield(P0, &HILL_GIANT).is_some(),
            "3/3 -> 1/1"
        );
        assert!(s.find_on_battlefield(P1, &SAVANNAH_LIONS).is_none());
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        assert_eq!(s.power(angel), Some(2));
    }
}

// ----- Gruesome Fate ------------------------------------------------------

#[test]
fn gruesome_fate_drains_for_each_creature_you_control() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT, SAVANNAH_LIONS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[GRUESOME_FATE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRUESOME_FATE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 20);
}

// ----- Impale -------------------------------------------------------------

#[test]
fn impale_destroys_target_creature() {
    let s = Scenario::new()
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[IMPALE])
        .mana(P0, ManaType::Black, 4)
        .build();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &IMPALE,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
}

// ----- Mastermind's Acquisition -------------------------------------------

#[test]
fn masterminds_acquisition_tutors_or_wishes() {
    let s = Scenario::new()
        .hand(P0, &[MASTERMINDS_ACQUISITION])
        .library(P0, &[FOREST, SERRA_ANGEL])
        .sideboard(P0, &[LIGHTNING_BOLT])
        .mana(P0, ManaType::Black, 4)
        .build();
    let s0 = resolve_top(&cast_mode(
        &s,
        P0,
        &MASTERMINDS_ACQUISITION,
        vec![],
        Payment::from_pool(),
        Some(0),
    ));
    let angel = find_in_library(&s0, P0, &SERRA_ANGEL).unwrap();
    let s0 = choose(&s0, P0, vec![angel]);
    assert!(s0.find_in_hand(P0, &SERRA_ANGEL).is_some());
    let s1 = resolve_top(&cast_mode(
        &s,
        P0,
        &MASTERMINDS_ACQUISITION,
        vec![],
        Payment::from_pool(),
        Some(1),
    ));
    let s1 = if s1.pending.is_some() {
        option(&s1, P0, 0)
    } else {
        s1
    };
    assert!(s1.find_in_hand(P0, &LIGHTNING_BOLT).is_some());
    assert!(s1.find_in_hand(P0, &SERRA_ANGEL).is_none());
}

// ----- Mausoleum Harpy ----------------------------------------------------

#[test]
fn mausoleum_harpy_grows_when_another_creature_dies_with_the_blessing() {
    for (others, counters) in [(7, 1), (6, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[MAUSOLEUM_HARPY, GRIZZLY_BEARS])
            .battlefield(P0, &vec![SWAMP; others])
            .hand(P0, &[LIGHTNING_BOLT, SWAMP])
            .mana(P0, ManaType::Red, 1)
            .build();
        let harpy = s.find_on_battlefield(P0, &MAUSOLEUM_HARPY).unwrap();
        let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
        assert!(s.has_keyword(harpy, Keyword::Flying));
        // Nine or ten permanents; the tenth is a land played now.
        let s = play_land(&s, P0, &SWAMP);
        assert_eq!(s.player(P0).citys_blessing, others == 7);
        let s = settle(&cast(
            &s,
            P0,
            &LIGHTNING_BOLT,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        ));
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
        assert_eq!(counters_on(&s, harpy), counters, "{others}");
    }
}

// ----- Oathsworn Vampire --------------------------------------------------

#[test]
fn oathsworn_vampire_enters_tapped_and_returns_after_life_gain() {
    // Without life gained this turn it can't be cast from the graveyard.
    let s = Scenario::new()
        .graveyard(P0, &[OATHSWORN_VAMPIRE])
        .mana(P0, ManaType::Black, 2)
        .build();
    let card = s.find_in_graveyard(P0, &OATHSWORN_VAMPIRE).unwrap();
    assert!(cast_from(&s, P0, card, vec![], Payment::from_pool()).is_err());
    let s = Scenario::new()
        .graveyard(P0, &[OATHSWORN_VAMPIRE])
        .hand(P0, &[INSPIRING_CLERIC])
        .mana(P0, ManaType::White, 4)
        .mana(P0, ManaType::Black, 2)
        .build();
    let s = settle(&cast(
        &s,
        P0,
        &INSPIRING_CLERIC,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).life, 24);
    let card = s.find_in_graveyard(P0, &OATHSWORN_VAMPIRE).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], Payment::from_pool()).unwrap());
    let vampire = s.find_on_battlefield(P0, &OATHSWORN_VAMPIRE).unwrap();
    assert!(s.object(vampire).unwrap().tapped);
}

// ----- Pitiless Plunderer -------------------------------------------------

#[test]
fn pitiless_plunderer_makes_a_treasure_when_another_creature_dies() {
    let s = Scenario::new()
        .battlefield(P0, &[PITILESS_PLUNDERER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 2)
        .build();
    let plunderer = s.find_on_battlefield(P0, &PITILESS_PLUNDERER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield_named(P0, "Treasure Token").is_some());
    // Its own death makes nothing more.
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(plunderer)],
        Payment::from_pool(),
    ));
    // Toughness 4 survives a bolt: it is still there.
    assert!(s.find_on_battlefield(P0, &PITILESS_PLUNDERER).is_some());
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Treasure Token")
            .count(),
        1
    );
}

// ----- Ravenous Chupacabra ------------------------------------------------

#[test]
fn ravenous_chupacabra_destroys_an_opponents_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[SERRA_ANGEL])
        .hand(P0, &[RAVENOUS_CHUPACABRA])
        .mana(P0, ManaType::Black, 4)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &RAVENOUS_CHUPACABRA,
        vec![],
        Payment::from_pool(),
    ));
    assert!(refused_targets(&s, Target::Object(bears)));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(angel)]));
    assert!(s.find_in_graveyard(P1, &SERRA_ANGEL).is_some());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

// ----- Reaver Ambush ------------------------------------------------------

#[test]
fn reaver_ambush_exiles_a_creature_with_power_three_or_less() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, TRAPJAW_TYRANT])
        .hand(P0, &[REAVER_AMBUSH])
        .mana(P0, ManaType::Black, 3)
        .build();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let tyrant = s.find_on_battlefield(P1, &TRAPJAW_TYRANT).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &REAVER_AMBUSH,
            vec![Target::Object(tyrant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = resolve_top(&cast(
        &s,
        P0,
        &REAVER_AMBUSH,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    ));
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_none());
    assert!(s.find_in_graveyard(P1, &HILL_GIANT).is_none(), "exiled");
}

// ----- Sadistic Skymarcher ------------------------------------------------

#[test]
fn sadistic_skymarcher_reveals_a_vampire_or_pays_one_more() {
    let build = |hand: &[OracleId], black: u32| {
        Scenario::new()
            .hand(P0, &[SADISTIC_SKYMARCHER])
            .hand(P0, hand)
            .mana(P0, ManaType::Black, black)
            .build()
    };
    let pay = |extra: Vec<AdditionalCost>| Payment {
        additional: extra,
        ..Payment::from_pool()
    };
    let s = build(&[], 4);
    assert!(
        try_cast(
            &s,
            P0,
            &SADISTIC_SKYMARCHER,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_ok()
    );
    let s = build(&[], 3);
    assert!(
        try_cast(
            &s,
            P0,
            &SADISTIC_SKYMARCHER,
            vec![],
            pay(vec![AdditionalCost::OneOf(1)])
        )
        .is_err()
    );
    let s = build(&[VAMPIRE_REVENANT, GRIZZLY_BEARS], 3);
    let revenant = s.find_in_hand(P0, &VAMPIRE_REVENANT).unwrap();
    let bears = s.find_in_hand(P0, &GRIZZLY_BEARS).unwrap();
    assert!(
        try_cast(
            &s,
            P0,
            &SADISTIC_SKYMARCHER,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(bears)
            ])
        )
        .is_err(),
        "not a Vampire"
    );
    let s = resolve_top(
        &try_cast(
            &s,
            P0,
            &SADISTIC_SKYMARCHER,
            vec![],
            pay(vec![
                AdditionalCost::OneOf(0),
                AdditionalCost::Reveal(revenant),
            ]),
        )
        .unwrap(),
    );
    let me = s.find_on_battlefield(P0, &SADISTIC_SKYMARCHER).unwrap();
    assert!(s.has_keyword(me, Keyword::Flying));
    assert!(s.has_keyword(me, Keyword::Lifelink));
}

// ----- Tomb Robber --------------------------------------------------------

#[test]
fn tomb_robber_explores_by_discarding_a_card() {
    for (top, land, to_graveyard) in [
        (FOREST, true, false),
        (HILL_GIANT, false, false),
        (HILL_GIANT, false, true),
    ] {
        let s = Scenario::new()
            .battlefield(P0, &[TOMB_ROBBER])
            .hand(P0, &[ISLAND])
            .library(P0, &[top, MOUNTAIN])
            .mana(P0, ManaType::Black, 1)
            .build();
        let robber = s.find_on_battlefield(P0, &TOMB_ROBBER).unwrap();
        assert!(s.has_keyword(robber, Keyword::Menace));
        let island = s.find_in_hand(P0, &ISLAND).unwrap();
        let i = ability_index(&s, robber, "explores");
        let s = activate(
            &s,
            P0,
            robber,
            i,
            vec![],
            Payment {
                additional: vec![AdditionalCost::Discard(island)],
                ..Payment::from_pool()
            },
        )
        .unwrap();
        let s = act(&s, GameAction::pass(P0));
        let s = act(&s, GameAction::pass(P1));
        let s = if let Some(Decision::EffectChoice {
            choice: EffectChoice::ChooseCards { candidates, .. },
            ..
        }) = s.pending.clone()
        {
            assert!(!land, "a land goes to the hand without asking");
            // Keep the nonland card on top, or put it into the graveyard.
            choose(&s, P0, if to_graveyard { candidates } else { vec![] })
        } else {
            assert!(land);
            s
        };
        if !land {
            assert_eq!(s.find_in_graveyard(P0, &HILL_GIANT).is_some(), to_graveyard);
        }
        assert!(s.find_in_graveyard(P0, &ISLAND).is_some());
        assert_eq!(s.find_in_hand(P0, &FOREST).is_some(), land);
        assert_eq!(counters_on(&s, robber), u32::from(!land));
    }
}

// ----- Twilight Prophet ---------------------------------------------------

#[test]
fn twilight_prophet_drains_for_the_revealed_cards_mana_value_with_the_blessing() {
    for (others, blessing) in [(9, true), (3, false)] {
        let s = Scenario::new()
            .step(Step::End)
            .active_player(P1)
            .battlefield(P0, &[TWILIGHT_PROPHET])
            .battlefield(P0, &vec![SWAMP; others])
            .library(P0, &[HILL_GIANT, FOREST])
            .unknown_library(P1, 5)
            .build();
        let prophet = s.find_on_battlefield(P0, &TWILIGHT_PROPHET).unwrap();
        assert!(s.has_keyword(prophet, Keyword::Flying));
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep
        });
        assert_eq!(s.player(P0).citys_blessing, blessing);
        let s = settle(&s);
        if blessing {
            assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
            assert_eq!(s.player(P1).life, 16);
            assert_eq!(s.player(P0).life, 24);
        } else {
            assert_eq!(s.player(P1).life, 20);
            assert_eq!(s.player(P0).life, 20);
        }
    }
}

// ----- Vona's Hunger ------------------------------------------------------

#[test]
fn vonas_hunger_sacrifices_one_or_half_with_the_blessing() {
    for (lands, sacrificed) in [(7, 1), (8, 2)] {
        let s = Scenario::new()
            .battlefield(P0, &vec![SWAMP; lands])
            .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
            .battlefield(P1, &[SAVANNAH_LIONS, SERRA_ANGEL, SUN_CRESTED_PTERODON])
            .hand(P0, &[VONAS_HUNGER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let lions = s.find_on_battlefield(P1, &SAVANNAH_LIONS).unwrap();
        let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
        let s = resolve_top(&cast(&s, P0, &VONAS_HUNGER, vec![], Payment::from_pool()));
        // Half of three rounded up is two; they choose.
        let chosen = if sacrificed == 1 {
            vec![lions]
        } else {
            vec![lions, angel]
        };
        let s = choose(&s, P1, chosen);
        let theirs = s.permanents().filter(|o| o.controller == P1).count();
        assert_eq!(theirs, 3 - sacrificed, "{lands} lands");
        assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    }
}

// ----- Voracious Vampire --------------------------------------------------

#[test]
fn voracious_vampire_boosts_a_vampire_you_control_including_itself() {
    let s = Scenario::new()
        .battlefield(P0, &[VAMPIRE_REVENANT, GRIZZLY_BEARS])
        .battlefield(P1, &[EXULTANT_SKYMARCHER])
        .hand(P0, &[VORACIOUS_VAMPIRE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let revenant = s.find_on_battlefield(P0, &VAMPIRE_REVENANT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let theirs = s.find_on_battlefield(P1, &EXULTANT_SKYMARCHER).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VORACIOUS_VAMPIRE,
        vec![],
        Payment::from_pool(),
    ));
    let me = s.find_on_battlefield(P0, &VORACIOUS_VAMPIRE).unwrap();
    assert!(s.has_keyword(me, Keyword::Menace));
    assert!(refused_targets(&s, Target::Object(bears)));
    assert!(refused_targets(&s, Target::Object(theirs)));
    let s = settle(&choose_targets(&s, P0, vec![Target::Object(revenant)]));
    assert_eq!(
        (s.power(revenant), s.toughness(revenant)),
        (Some(4), Some(2))
    );
    assert!(s.has_keyword(revenant, Keyword::Menace));
    assert_eq!(s.power(me), Some(2));
}

/// Tetzimoc: its reveal ability works from the hand during its owner's
/// turn (prey counters); entering destroys each opponent's creature with
/// a prey counter.
#[test]
fn tetzimoc_primal_death_marks_prey_from_hand_and_destroys_it() {
    let prey = CounterKind::Named("prey".to_string());
    let s = Scenario::new()
        .hand(P0, &[TETZIMOC_PRIMAL_DEATH])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES])
        .mana(P0, ManaType::Black, 7)
        .build();
    let card = s.find_in_hand(P0, &TETZIMOC_PRIMAL_DEATH).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let elves = s.find_on_battlefield(P1, &LLANOWAR_ELVES).unwrap();
    let idx = ability_index(&s, card, "prey counter on target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            card,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.object(bears).unwrap().counter(&prey), 1);
    assert!(s.find_in_hand(P0, &TETZIMOC_PRIMAL_DEATH).is_some());
    let s = resolve_top(&cast(
        &s,
        P0,
        &TETZIMOC_PRIMAL_DEATH,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&s);
    assert!(
        s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
        "prey destroyed"
    );
    assert!(s.object(elves).is_some_and(|o| o.is_on_battlefield()));
}

#[test]
fn tetzimoc_primal_death_reveal_only_during_your_turn() {
    let s = Scenario::new()
        .active_player(P1)
        .hand(P0, &[TETZIMOC_PRIMAL_DEATH])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Black, 1)
        .build();
    let s = act(&s, GameAction::pass(P1));
    let card = s.find_in_hand(P0, &TETZIMOC_PRIMAL_DEATH).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let idx = ability_index(&s, card, "prey counter on target");
    assert!(
        activate(
            &s,
            P0,
            card,
            idx,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err()
    );
}

/// Ruling: for a creature you own that an opponent controls, the cards come
/// from the top of your library (its owner's).
#[test]
fn dead_mans_chest_takes_cards_from_the_owners_library() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[HARMLESS_OFFERING, DEAD_MANS_CHEST, LIGHTNING_BOLT])
        .library(P0, &[FOREST, ISLAND, MOUNTAIN])
        .library(P1, &[PLAINS, SWAMP, PLAINS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let mut s = give_away(&s, P0, bears);
    s.players[0].mana_pool.add(ManaType::Black, 2);
    s.players[0].mana_pool.add(ManaType::Red, 1);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DEAD_MANS_CHEST,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let s = settle(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).library.len(), 1, "two from my library");
    assert_eq!(s.player(P1).library.len(), 3);
}

/// Ruling: Pitiless Plunderer dying at the same time as other creatures sees
/// them die (a Treasure for each other creature, none for itself).
#[test]
fn pitiless_plunderer_triggers_for_creatures_dying_with_it() {
    let s = Scenario::new()
        .battlefield(P0, &[PITILESS_PLUNDERER, GRIZZLY_BEARS])
        .hand(P0, &[TERGRIDS_SHADOW])
        .mana(P0, ManaType::Black, 2)
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = settle(&resolve_top(&cast(
        &s,
        P0,
        &TERGRIDS_SHADOW,
        vec![],
        Payment::from_pool(),
    )));
    assert!(s.find_on_battlefield(P0, &PITILESS_PLUNDERER).is_none());
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_none());
    let treasures = s
        .permanents()
        .filter(|o| o.controller == P0 && o.card.name == "Treasure Token")
        .count();
    assert_eq!(treasures, 1);
}
