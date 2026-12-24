//! Modern Horizons (MH1): blue cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The payment for a flashback cast.
fn flashback() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    }
}

fn obj(id: ObjectId) -> Vec<Target> {
    vec![Target::Object(id)]
}

/// P0 casts `card` from hand and it and its enters trigger resolve, up to a
/// decision.
fn enter(s: &GameState, card: &OracleId) -> GameState {
    resolve_stack(&play(s, P0, card, vec![]))
}

/// The creature `source`'s combat damage trigger resolved, after an
/// unblocked attack.
fn connects(s: &GameState, attacker: ObjectId) -> GameState {
    resolve_stack(&hit_unblocked(s, attacker))
}

// ----- Archmage's Charm --------------------------------------------------------

#[test]
fn archmages_charm_counters_draws_or_takes_a_cheap_permanent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[ARCHMAGES_CHARM])
        .battlefield(P1, &[GRIZZLY_BEARS, LLANOWAR_ELVES, FOREST])
        .unknown_library(P1, 5)
        .build();
    let on = |mode, targets| {
        cast_mode(
            &s,
            P0,
            &ARCHMAGES_CHARM,
            targets,
            Payment::from_pool(),
            Some(mode),
        )
    };
    let drew = resolve_top(&on(1, vec![Target::Player(P1)]));
    assert_eq!(drew.player(P1).hand.len(), 2);

    let elves = bf(&s, P1, &LLANOWAR_ELVES);
    let took = resolve_top(&on(2, obj(elves)));
    assert_eq!(bf(&took, P0, &LLANOWAR_ELVES), elves);
    // Not until end of turn.
    let later = advance_until(&took, |s| s.turn.number == 2);
    assert_eq!(bf(&later, P0, &LLANOWAR_ELVES), elves);
    // Mana value 2, and a land.
    let card = s.find_in_hand(P0, &ARCHMAGES_CHARM).unwrap();
    for wrong in [GRIZZLY_BEARS, FOREST] {
        let refused = apply(
            &s,
            GameAction::cast(P0, card)
                .targets(obj(bf(&s, P1, &wrong)))
                .payment(Payment::from_pool())
                .mode(Some(2))
                .build(),
            &ApplyFlags::NONE,
        );
        assert!(refused.is_err());
    }
}

#[test]
fn archmages_charm_counters_a_spell() {
    let s = plenty(plenty(Scenario::new().active_player(P1), P0), P1)
        .hand(P0, &[ARCHMAGES_CHARM])
        .hand(P1, &[GRIZZLY_BEARS])
        .build();
    let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    let bears = spell_at(&s, 0);
    let s = act(&s, GameAction::pass(P1));
    let s = cast_mode(
        &s,
        P0,
        &ARCHMAGES_CHARM,
        obj(bears),
        Payment::from_pool(),
        Some(0),
    );
    let s = resolve_top(&s);
    assert!(s.stack.is_empty() && s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
}

// ----- Bazaar Trademage, Faerie Seer, Pondering Mage, Tribute Mage -------------

#[test]
fn bazaar_trademage_draws_two_then_discards_three() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BAZAAR_TRADEMAGE, FOREST, ISLAND])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN])
        .build();
    let s = enter(&s, &BAZAAR_TRADEMAGE);
    // Both cards were drawn before the discard.
    assert_eq!(s.player(P0).hand.len(), 4);
    let picks = [SWAMP, FOREST, ISLAND].map(|c| s.find_in_hand(P0, &c).unwrap());
    let s = choose(&s, P0, picks.to_vec());
    assert_eq!(s.player(P0).hand.len(), 1);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    assert!(s.has_keyword(bf(&s, P0, &BAZAAR_TRADEMAGE), Keyword::Flying));
}

#[test]
fn faerie_seer_scries_two() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FAERIE_SEER])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN])
        .build();
    let s = enter(&s, &FAERIE_SEER);
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert_eq!(s.player(P0).library.last(), Some(&swamp));
    assert_eq!(
        s.player(P0).library.first().copied(),
        find_in_library(&s, P0, &PLAINS)
    );
}

#[test]
fn pondering_mage_reorders_three_and_may_shuffle_before_drawing() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PONDERING_MAGE])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN, FOREST])
        .build();
    let s = enter(&s, &PONDERING_MAGE);
    let order = [MOUNTAIN, SWAMP, PLAINS].map(|c| find_in_library(&s, P0, &c).unwrap());
    let s = choose(&s, P0, order.to_vec());
    assert!(s.player(P0).hand.is_empty(), "the shuffle is asked first");
    let kept = option(&s, P0, 0);
    assert!(kept.find_in_hand(P0, &MOUNTAIN).is_some());
    let shuffled = option(&s, P0, 1);
    assert_eq!(shuffled.player(P0).hand.len(), 1);
}

#[test]
fn tribute_mage_finds_an_artifact_with_mana_value_two() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TRIBUTE_MAGE])
        .library(P0, &[ORNITHOPTER, HOWLING_MINE, GRIZZLY_BEARS])
        .build();
    let s = enter(&s, &TRIBUTE_MAGE);
    let declined = option(&s, P0, 0);
    assert!(declined.player(P0).hand.is_empty());
    let s = option(&s, P0, 1);
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    for wrong in [ORNITHOPTER, GRIZZLY_BEARS] {
        let picked = GameAction::ChooseObjects {
            player: P0,
            objects: vec![find(&wrong)],
        };
        assert!(apply(&s, picked, &ApplyFlags::NONE).is_err());
    }
    let s = choose(&s, P0, vec![find(&HOWLING_MINE)]);
    assert!(s.find_in_hand(P0, &HOWLING_MINE).is_some());
}

// ----- Blizzard Strix ----------------------------------------------------------

#[test]
fn blizzard_strix_blinks_until_the_next_end_step() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLIZZARD_STRIX])
        .battlefield(P0, &[SNOW_COVERED_ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    let s = play(&s, P0, &BLIZZARD_STRIX, vec![]);
    let strix = bf(&s, P0, &BLIZZARD_STRIX);
    let on_itself = GameAction::ChooseTargets {
        player: P0,
        targets: obj(strix),
    };
    assert!(apply(&s, on_itself, &ApplyFlags::NONE).is_err());
    let s = resolve_top(&choose_targets(&s, P0, obj(bears)));
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    assert_eq!(s.exile.len(), 1);
    let s = through_end_step(&s);
    assert_ne!(bf(&s, P1, &GRIZZLY_BEARS), bears);
}

#[test]
fn blizzard_strix_needs_another_snow_permanent() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[BLIZZARD_STRIX])
        .battlefield(P0, &[ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, SNOW_COVERED_ISLAND])
        .build();
    let s = play(&s, P0, &BLIZZARD_STRIX, vec![]);
    assert!(s.stack.is_empty() && s.pending.is_none());
}

// ----- Chillerpillar -----------------------------------------------------------

#[test]
fn chillerpillar_flies_once_monstrous() {
    let mut scenario = Scenario::new().battlefield(P0, &[CHILLERPILLAR]);
    for _ in 0..4 {
        scenario = scenario.battlefield(P0, &[ISLAND]);
    }
    let s = scenario
        .battlefield(
            P0,
            &[SNOW_COVERED_ISLAND, SNOW_COVERED_ISLAND, ISLAND, ISLAND],
        )
        .build();
    let insect = bf(&s, P0, &CHILLERPILLAR);
    let i = ability_index(&s, insect, "Monstrosity");
    let islands = s.find_all_on_battlefield(P0, &ISLAND);
    let snow = s.find_all_on_battlefield(P0, &SNOW_COVERED_ISLAND);
    // {S} is paid only with mana from snow sources (107.4h).
    assert!(activate(&s, P0, insect, i, vec![], Payment::tap(&islands)).is_err());
    assert!(!s.has_keyword(insect, Keyword::Flying));
    let lands: Vec<ObjectId> = islands[..4].iter().chain(&snow).copied().collect();
    let s = resolve_top(&activate(&s, P0, insect, i, vec![], Payment::tap(&lands)).unwrap());
    assert!(is_monstrous(&s, insect));
    assert_eq!(pt(&s, insect), (5, 5));
    assert!(s.has_keyword(insect, Keyword::Flying));
}

// ----- Cunning Evasion ---------------------------------------------------------

#[test]
fn cunning_evasion_may_save_a_blocked_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[CUNNING_EVASION, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = resolve_top(&block(&s, P1, bf(&s, P1, &HILL_GIANT), bears));
    let kept = option(&s, P0, 0);
    assert!(kept.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &GRIZZLY_BEARS).is_some());
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20);
    assert_eq!(s.object(bf(&s, P1, &HILL_GIANT)).unwrap().damage, 0);
}

// ----- Echo of Eons, Scour All Possibilities (flashback) -----------------------

#[test]
fn echo_of_eons_refills_both_hands_and_flashes_back() {
    let s = Scenario::new()
        .hand(P0, &[ECHO_OF_EONS, FOREST])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 10)
        .unknown_hand(P1, 2)
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P1, 10)
        .mana(P0, ManaType::Blue, 9)
        .build();
    let s = play(&s, P0, &ECHO_OF_EONS, vec![]);
    for p in [P0, P1] {
        assert_eq!(s.player(p).hand.len(), 7);
    }
    assert_eq!(
        (s.player(P0).library.len(), s.player(P1).library.len()),
        (5, 6)
    );
    // It isn't shuffled in: it was still on the stack.
    assert_eq!(s.player(P0).graveyard.len(), 1);
    let card = s.find_in_graveyard(P0, &ECHO_OF_EONS).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    exiled(&s, &ECHO_OF_EONS);
    assert_eq!(s.player(P0).hand.len(), 7);
    assert_eq!(s.player(P0).library.len(), 5);
}

#[test]
fn scour_all_possibilities_scries_then_draws_from_either_zone() {
    let s = plenty(Scenario::new(), P0)
        .graveyard(P0, &[SCOUR_ALL_POSSIBILITIES])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN])
        .build();
    let card = s.find_in_graveyard(P0, &SCOUR_ALL_POSSIBILITIES).unwrap();
    let s = resolve_top(&cast_from(&s, P0, card, vec![], flashback()).unwrap());
    let swamp = find_in_library(&s, P0, &SWAMP).unwrap();
    let s = choose(&s, P0, vec![swamp]);
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
    exiled(&s, &SCOUR_ALL_POSSIBILITIES);
}

// ----- Everdream ---------------------------------------------------------------

/// Spliced onto any instant or sorcery, its draw comes last and it stays in
/// hand; not onto a creature spell.
#[test]
fn everdream_splices_onto_an_instant_but_not_a_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[EVERDREAM, SHOCK, GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let payment = || Payment {
        additional: vec![AdditionalCost::Splice(
            s.find_in_hand(P0, &EVERDREAM).unwrap(),
        )],
        ..Payment::from_pool()
    };
    assert!(try_cast(&s, P0, &GRIZZLY_BEARS, vec![], payment()).is_err());
    let cast = cast(&s, P0, &SHOCK, vec![Target::Player(P1)], payment());
    // {R} and the splice cost {2}{U}.
    assert_eq!(cast.player(P0).mana_pool.units.len(), 54 - 4);
    let done = resolve_top(&cast);
    assert_eq!(done.player(P1).life, 18);
    assert!(done.find_in_hand(P0, &EVERDREAM).is_some());
    // Everdream, the Bears and the card drawn.
    assert_eq!(done.player(P0).hand.len(), 3);
}

// ----- Eyekite, Oneirophage ----------------------------------------------------

#[test]
fn eyekite_and_oneirophage_grow_with_cards_drawn() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[EYEKITE, ONEIROPHAGE])
        .hand(P0, &[EVERDREAM, EVERDREAM])
        .unknown_library(P0, 5)
        .build();
    let (kite, squid) = (bf(&s, P0, &EYEKITE), bf(&s, P0, &ONEIROPHAGE));
    let s = resolve_stack(&play(&s, P0, &EVERDREAM, vec![]));
    assert_eq!((pt(&s, kite), pt(&s, squid)), ((1, 2), (2, 3)));
    let s = resolve_stack(&play(&s, P0, &EVERDREAM, vec![]));
    assert_eq!((pt(&s, kite), pt(&s, squid)), ((3, 2), (3, 4)));
}

/// Drawing two at once is two draws (121.2).
#[test]
fn oneirophage_triggers_for_each_card() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[ONEIROPHAGE])
        .hand(P0, &[ARCHMAGES_CHARM])
        .unknown_library(P0, 5)
        .build();
    let you = vec![Target::Player(P0)];
    let s = cast_mode(&s, P0, &ARCHMAGES_CHARM, you, Payment::from_pool(), Some(1));
    let s = resolve_stack(&s);
    assert_eq!(pt(&s, bf(&s, P0, &ONEIROPHAGE)), (3, 4));
}

// ----- Force of Negation -------------------------------------------------------

fn pitched(s: &GameState, card: &OracleId) -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Printed),
        additional: vec![AdditionalCost::Exile(s.find_in_hand(P0, card).unwrap())],
        ..Payment::default()
    }
}

/// On the opponent's turn: a blue card pays for it, and the countered spell
/// is exiled.
#[test]
fn force_of_negation_is_free_on_their_turn() {
    let s = plenty(Scenario::new().active_player(P1), P1)
        .hand(P0, &[FORCE_OF_NEGATION, FAERIE_SEER, GRIZZLY_BEARS])
        .hand(P1, &[SHOCK, HILL_GIANT])
        .build();
    let creature = cast(&s, P1, &HILL_GIANT, vec![], Payment::from_pool());
    let creature = act(&creature, GameAction::pass(P1));
    let on = |s: &GameState, pitch: &OracleId| {
        try_cast(
            s,
            P0,
            &FORCE_OF_NEGATION,
            obj(spell_at(s, 0)),
            pitched(s, pitch),
        )
    };
    assert!(on(&creature, &FAERIE_SEER).is_err());

    let s = cast(
        &s,
        P1,
        &SHOCK,
        vec![Target::Player(P0)],
        Payment::from_pool(),
    );
    let s = act(&s, GameAction::pass(P1));
    assert!(on(&s, &GRIZZLY_BEARS).is_err(), "a green card");
    let s = resolve_top(&on(&s, &FAERIE_SEER).unwrap());
    assert!(s.stack.is_empty() && s.player(P0).life == 20);
    exiled(&s, &FAERIE_SEER);
    exiled(&s, &SHOCK);
}

#[test]
fn force_of_negation_costs_its_mana_on_your_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[FORCE_OF_NEGATION, FAERIE_SEER, SHOCK])
        .build();
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let shock = obj(spell_at(&s, 0));
    let free = pitched(&s, &FAERIE_SEER);
    assert!(try_cast(&s, P0, &FORCE_OF_NEGATION, shock.clone(), free).is_err());
    assert!(try_cast(&s, P0, &FORCE_OF_NEGATION, shock, Payment::from_pool()).is_ok());
}

// ----- Iceberg Cancrix, Marit Lage's Slumber (snow permanents entering) --------

#[test]
fn iceberg_cancrix_may_mill_when_a_snow_permanent_enters() {
    let s = Scenario::new()
        .battlefield(P0, &[ICEBERG_CANCRIX])
        .hand(P0, &[SNOW_COVERED_ISLAND, ISLAND])
        .unknown_library(P1, 5)
        .build();
    assert!(play_land(&s, P0, &ISLAND).stack.is_empty());
    let s = play_land(&s, P0, &SNOW_COVERED_ISLAND);
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert!(option(&s, P0, 0).player(P1).graveyard.is_empty());
    assert_eq!(option(&s, P0, 1).player(P1).graveyard.len(), 2);
}

#[test]
fn marit_lages_slumber_scries_for_itself_and_other_snow_permanents() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MARIT_LAGES_SLUMBER, SNOW_COVERED_ISLAND, ISLAND])
        .unknown_library(P0, 5)
        .build();
    let s = keep_all(&enter(&s, &MARIT_LAGES_SLUMBER));
    assert!(play_land(&s, P0, &ISLAND).stack.is_empty());
    let s = keep_all(&resolve_top(&play_land(&s, P0, &SNOW_COVERED_ISLAND)));
    assert!(s.stack.is_empty());
}

#[test]
fn marit_lages_slumber_wakes_with_ten_snow_permanents() {
    let snow = |n: usize| {
        let lands = vec![SNOW_COVERED_ISLAND; n];
        at_upkeep_of(
            Scenario::new()
                .battlefield(P0, &[MARIT_LAGES_SLUMBER])
                .battlefield(P0, &lands),
            P0,
        )
    };
    // It counts itself: nine lands are enough, eight aren't.
    assert!(snow(8).stack.is_empty());
    let s = snow(9);
    assert_eq!(s.stack.len(), 1);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P0, &MARIT_LAGES_SLUMBER).is_some());
    let token = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| s.characteristics(**id).unwrap().name == "Marit Lage")
        .unwrap();
    assert_eq!(pt(&s, token), (20, 20));
    assert!(s.has_keyword(token, Keyword::Indestructible));
}

// ----- Mirrodin Besieged -------------------------------------------------------

#[test]
fn mirrodin_besieged_mirran_makes_a_myr_for_each_artifact_spell() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[MIRRODIN_BESIEGED, ORNITHOPTER, FAERIE_SEER])
        .unknown_library(P0, 5)
        .build();
    let s = option(&enter(&s, &MIRRODIN_BESIEGED), P0, 0);
    let seer = cast(&s, P0, &FAERIE_SEER, vec![], Payment::from_pool());
    assert_eq!(seer.stack.len(), 1);
    // The trigger resolves before the spell.
    let s = resolve_top(&cast(&s, P0, &ORNITHOPTER, vec![], Payment::default()));
    assert_eq!(s.stack.len(), 1);
    assert_eq!(s.permanents_controlled_by(P0).len(), 2);
    let s = through_end_step(&s);
    assert_eq!(s.player(P0).hand.len(), 1, "not the Phyrexian ability");
}

/// The card it discards may be the fifteenth.
#[test]
fn mirrodin_besieged_phyrexian_wins_with_fifteen_artifact_cards() {
    let position = |artifacts: usize| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[MIRRODIN_BESIEGED, ORNITHOPTER])
            .graveyard(P0, &vec![ORNITHOPTER; artifacts])
            .unknown_library(P0, 5)
            .build();
        let s = option(&enter(&s, &MIRRODIN_BESIEGED), P0, 1);
        let s = advance_until(&s, |s| s.turn.step == Step::End);
        let s = if s.pending.is_some() {
            choose_targets(&s, P0, vec![Target::Player(P1)])
        } else {
            s
        };
        let s = resolve_top(&s);
        // Drew first: two cards to choose from.
        assert_eq!(s.player(P0).hand.len(), 2);
        let artifact = s.find_in_hand(P0, &ORNITHOPTER).unwrap();
        choose(&s, P0, vec![artifact])
    };
    assert!(!position(13).is_finished());
    assert!(position(14).is_finished());
}

// ----- Ninjas ------------------------------------------------------------------

#[test]
fn mist_syndicate_naga_multiplies() {
    let s = Scenario::new()
        .battlefield(P0, &[MIST_SYNDICATE_NAGA])
        .unknown_library(P1, 5)
        .build();
    let s = connects(&s, bf(&s, P0, &MIST_SYNDICATE_NAGA));
    let nagas = s.find_all_on_battlefield(P0, &MIST_SYNDICATE_NAGA);
    assert_eq!(nagas.len(), 2);
    assert_eq!(pt(&s, nagas[1]), (3, 1));
}

#[test]
fn moonblade_shinobi_ninjutsus_in_and_makes_an_illusion() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[MOONBLADE_SHINOBI])
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = to_declare_blockers(&attack(&s, P0, &[bears], P1));
    let s = act(&s, GameAction::declare_blockers(P1, vec![]).build());
    let ninja = s.find_in_hand(P0, &MOONBLADE_SHINOBI).unwrap();
    let i = ability_index(&s, ninja, "Ninjutsu");
    let payment = Payment {
        additional: vec![AdditionalCost::Return(bears)],
        ..Payment::tap(&s.find_all_on_battlefield(P0, &ISLAND))
    };
    let s = resolve_top(&activate(&s, P0, ninja, i, vec![], payment).unwrap());
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.player(P1).life, 17);
    let s = resolve_stack(&s);
    let illusion = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| s.characteristics(**id).unwrap().name == "Illusion Token")
        .unwrap();
    assert_eq!(pt(&s, illusion), (1, 1));
    assert!(s.has_keyword(illusion, Keyword::Flying));
}

#[test]
fn phantom_ninja_cant_be_blocked() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[PHANTOM_NINJA])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let ninja = bf(&s, P0, &PHANTOM_NINJA);
    let s = attack(&s, P0, &[ninja], P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage
            || matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    if s.pending.is_some() {
        assert!(try_declare_blocks(&s, P1, &[(bf(&s, P1, &GRIZZLY_BEARS), ninja)]).is_err());
    }
}

/// The Ninja that enters may bring it back from the graveyard.
#[test]
fn smoke_shroud_returns_attached_to_a_ninja() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PHANTOM_NINJA, GRIZZLY_BEARS])
        .graveyard(P0, &[SMOKE_SHROUD])
        .build();
    let not_a_ninja = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(not_a_ninja.stack.is_empty() && not_a_ninja.pending.is_none());
    let s = enter(&s, &PHANTOM_NINJA);
    let declined = option(&s, P0, 0);
    assert!(declined.find_in_graveyard(P0, &SMOKE_SHROUD).is_some());
    let s = option(&s, P0, 1);
    let ninja = bf(&s, P0, &PHANTOM_NINJA);
    assert_eq!(
        s.object(bf(&s, P0, &SMOKE_SHROUD)).unwrap().attached_to,
        Some(ninja)
    );
    assert_eq!(pt(&s, ninja), (3, 3));
    assert!(s.has_keyword(ninja, Keyword::Flying));
}

// ----- Phantasmal Form ---------------------------------------------------------

#[test]
fn phantasmal_form_makes_up_to_two_illusions_until_end_of_turn() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PHANTASMAL_FORM])
        .battlefield(P0, &[LLANOWAR_ELVES])
        .battlefield(P1, &[HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let (elves, giant) = (bf(&s, P0, &LLANOWAR_ELVES), bf(&s, P1, &HILL_GIANT));
    let none = play(&s, P0, &PHANTASMAL_FORM, vec![]);
    assert_eq!((none.player(P0).hand.len(), pt(&none, elves)), (1, (1, 1)));
    let targets = vec![Target::Object(elves), Target::Object(giant)];
    let s = play(&s, P0, &PHANTASMAL_FORM, targets);
    assert_eq!(s.player(P0).hand.len(), 1);
    for id in [elves, giant] {
        assert_eq!(pt(&s, id), (3, 3));
        assert!(s.has_keyword(id, Keyword::Flying));
    }
    let c = s.characteristics(elves).unwrap();
    assert!(
        ["Elf", "Druid", "Illusion"]
            .iter()
            .all(|t| c.has_subtype(t))
    );
    assert!(
        [Color::Green, Color::Blue]
            .iter()
            .all(|k| c.colors.contains(k))
    );
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(pt(&s, elves), (1, 1));
}

// ----- Scuttling Sliver --------------------------------------------------------

#[test]
fn scuttling_sliver_lets_your_slivers_untap() {
    let s = Scenario::new()
        .battlefield(P0, &[SCUTTLING_SLIVER])
        .battlefield_tapped(P0, &[GALERIDER_SLIVER])
        .battlefield(P1, &[GALERIDER_SLIVER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = bf(&s, P1, &GALERIDER_SLIVER);
    let untaps = |id| {
        s.abilities_of(id)
            .iter()
            .any(|a| matches!(a, Ability::Activated(_)))
    };
    assert!(!untaps(theirs) && untaps(bf(&s, P0, &SCUTTLING_SLIVER)));
    let s = use_ability(&s, P0, &GALERIDER_SLIVER, "Untap this creature", vec![]).unwrap();
    let s = resolve_top(&s);
    assert!(!s.object(bf(&s, P0, &GALERIDER_SLIVER)).unwrap().tapped);
}

// ----- Spell Snuff -------------------------------------------------------------

#[test]
fn spell_snuff_draws_at_five_or_less_life() {
    for (life, drawn) in [(6, 0), (5, 1)] {
        let s = plenty(plenty(Scenario::new().active_player(P1), P0), P1)
            .life(P0, life)
            .hand(P0, &[SPELL_SNUFF])
            .hand(P1, &[GRIZZLY_BEARS])
            .unknown_library(P0, 3)
            .build();
        let s = cast(&s, P1, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        let bears = spell_at(&s, 0);
        let s = act(&s, GameAction::pass(P1));
        let s = play(&s, P0, &SPELL_SNUFF, obj(bears));
        assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_some());
        assert_eq!(s.player(P0).hand.len(), drawn);
    }
}

// ----- Stream of Thought -------------------------------------------------------

#[test]
fn stream_of_thought_mills_and_then_shuffles_cards_back() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[STREAM_OF_THOUGHT])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN, FOREST, ISLAND])
        .unknown_library(P1, 9)
        .build();
    // Milling yourself, the cards just milled may be chosen too.
    let own = play(&s, P0, &STREAM_OF_THOUGHT, vec![Target::Player(P0)]);
    let picks = [SWAMP, GRIZZLY_BEARS].map(|c| own.find_in_graveyard(P0, &c).unwrap());
    let own = choose(&own, P0, picks.to_vec());
    assert_eq!(own.player(P0).library.len(), 3);
    // Three milled cards and the Stream itself, which can't choose itself.
    assert_eq!(own.player(P0).graveyard.len(), 4);

    let payment = Payment {
        additional: vec![AdditionalCost::Replicate {
            instance: 0,
            times: 1,
        }],
        ..Payment::from_pool()
    };
    let s = cast(
        &s,
        P0,
        &STREAM_OF_THOUGHT,
        vec![Target::Player(P1)],
        payment,
    );
    // The copy may have a new target; it keeps this one.
    let s = choose_targets(&resolve_top(&s), P0, vec![Target::Player(P1)]);
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    assert_eq!(s.player(P1).graveyard.len(), 4);
    let s = choose(&s, P0, vec![]);
    let s = choose(&resolve_top(&s), P0, vec![]);
    assert_eq!(s.player(P1).graveyard.len(), 8);
    assert!(s.stack.is_empty());
}

// ----- String of Disappearances ------------------------------------------------

#[test]
fn string_of_disappearances_goes_on_while_they_pay() {
    let s = Scenario::new()
        .hand(P0, &[STRING_OF_DISAPPEARANCES])
        .mana(P0, ManaType::Blue, 1)
        .mana(P1, ManaType::Blue, 2)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let (bears, giant) = (bf(&s, P1, &GRIZZLY_BEARS), bf(&s, P0, &HILL_GIANT));
    let asked = play(&s, P0, &STRING_OF_DISAPPEARANCES, obj(bears));
    assert!(asked.find_in_hand(P1, &GRIZZLY_BEARS).is_some());
    assert!(pay(&asked, P1, None).stack.is_empty());
    let paid = pay(&asked, P1, Some(Payment::from_pool()));
    let s = choose_targets(&option(&paid, P1, 1), P1, obj(giant));
    let s = resolve_top(&s);
    assert!(s.find_in_hand(P0, &HILL_GIANT).is_some());
}

// ----- Twisted Reflection ------------------------------------------------------

#[test]
fn twisted_reflection_shrinks_switches_or_both() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[TWISTED_REFLECTION])
        .battlefield(P1, &[EYEKITE, HILL_GIANT])
        .build();
    let (kite, giant) = (bf(&s, P1, &EYEKITE), bf(&s, P1, &HILL_GIANT));
    let one = |mode, id| {
        let s = cast_mode(
            &s,
            P0,
            &TWISTED_REFLECTION,
            obj(id),
            Payment::from_pool(),
            Some(mode),
        );
        assert_eq!(s.player(P0).mana_pool.units.len(), 54 - 2);
        resolve_top(&s)
    };
    assert_eq!(pt(&one(0, giant), giant), (-3, 3));
    assert_eq!(pt(&one(1, kite), kite), (2, 1));

    let card = s.find_in_hand(P0, &TWISTED_REFLECTION).unwrap();
    let both = GameAction::cast(P0, card)
        .modes(vec![0, 1])
        .targets(vec![Target::Object(giant), Target::Object(kite)])
        .payment(Payment::from_pool());
    let s = act(&s, both.build());
    assert_eq!(s.player(P0).mana_pool.units.len(), 54 - 3);
    let s = resolve_top(&s);
    assert_eq!((pt(&s, giant), pt(&s, kite)), ((-3, 3), (2, 1)));
}

// ----- Urza, Lord High Artificer -----------------------------------------------

#[test]
fn urza_makes_a_construct_whose_tap_makes_blue_mana() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[URZA_LORD_HIGH_ARTIFICER])
        .battlefield(P0, &[ORNITHOPTER])
        .build();
    let s = enter(&s, &URZA_LORD_HIGH_ARTIFICER);
    let urza = bf(&s, P0, &URZA_LORD_HIGH_ARTIFICER);
    let construct = *s
        .permanents_controlled_by(P0)
        .iter()
        .find(|id| s.characteristics(**id).unwrap().name == "Construct Token")
        .unwrap();
    assert_eq!(pt(&s, construct), (2, 2));
    let i = s
        .abilities_of(urza)
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let before = s.player(P0).mana_pool.units.len();
    // Urza isn't an artifact; a summoning-sick Construct will do.
    assert!(activate(&s, P0, urza, i, vec![], tapping(&[urza])).is_err());
    let s = activate(&s, P0, urza, i, vec![], tapping(&[construct])).unwrap();
    assert!(s.object(construct).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.units.len(), before + 1);
    assert!(activate(&s, P0, urza, i, vec![], tapping(&[construct])).is_err());
}

#[test]
fn urza_plays_the_exiled_card_free_this_turn() {
    let s = Scenario::new()
        .battlefield(P0, &[URZA_LORD_HIGH_ARTIFICER])
        .mana(P0, ManaType::Colorless, 5)
        .library(P0, &[HILL_GIANT])
        .unknown_library(P1, 5)
        .build();
    let s =
        resolve_top(&use_ability(&s, P0, &URZA_LORD_HIGH_ARTIFICER, "Shuffle", vec![]).unwrap());
    let giant = exiled(&s, &HILL_GIANT);
    let cast = resolve_top(&cast_from(&s, P0, giant, vec![], free()).unwrap());
    assert!(cast.find_on_battlefield(P0, &HILL_GIANT).is_some());
    let later = advance_until(&s, |s| s.turn.number == 2);
    assert!(cast_from(&later, P0, giant, vec![], free()).is_err());
    assert_eq!(exiled(&later, &HILL_GIANT), giant);
}

// ----- Watcher for Tomorrow ----------------------------------------------------

#[test]
fn watcher_for_tomorrow_keeps_a_card_until_it_leaves() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WATCHER_FOR_TOMORROW, SHOCK])
        .library(P0, &[SWAMP, PLAINS, MOUNTAIN, FOREST, ISLAND])
        .build();
    let s = play(&s, P0, &WATCHER_FOR_TOMORROW, vec![]);
    let watcher = bf(&s, P0, &WATCHER_FOR_TOMORROW);
    assert!(s.object(watcher).unwrap().tapped);
    // Killed in response: its leaving comes first and finds no card.
    let dead = cast(&s, P0, &SHOCK, obj(watcher), Payment::from_pool());
    let dead = resolve_top(&resolve_top(&dead));
    let dead = resolve_top(&dead);
    let plains = find_in_library(&dead, P0, &PLAINS).unwrap();
    let dead = choose(&dead, P0, vec![plains]);
    assert!(dead.stack.is_empty() && dead.player(P0).hand.is_empty());
    assert_eq!(dead.exile.len(), 1);

    let s = resolve_top(&s);
    let plains = find_in_library(&s, P0, &PLAINS).unwrap();
    let s = choose(&s, P0, vec![plains]);
    assert_eq!((s.exile.len(), s.player(P0).library.len()), (1, 4));
    assert_eq!(
        s.player(P0).library.first().copied(),
        find_in_library(&s, P0, &ISLAND)
    );
    let s = resolve_stack(&cast(&s, P0, &SHOCK, obj(watcher), Payment::from_pool()));
    assert!(s.find_in_hand(P0, &PLAINS).is_some());
}

// ----- Windcaller Aven ---------------------------------------------------------

#[test]
fn windcaller_aven_gives_flying_when_cycled() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[WINDCALLER_AVEN])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 3)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = choose_targets(&cycle(&s, P0, &WINDCALLER_AVEN), P0, obj(bears));
    let s = resolve_stack(&s);
    assert!(s.has_keyword(bears, Keyword::Flying));
    assert_eq!(s.player(P0).hand.len(), 1);
}

// ----- Winter's Rest -----------------------------------------------------------

#[test]
fn winters_rest_holds_the_creature_while_you_have_another_snow_permanent() {
    let on = |land: OracleId| {
        let s = plenty(Scenario::new(), P0)
            .hand(P0, &[WINTERS_REST])
            .battlefield(P0, &[land])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .unknown_library(P1, 5)
            .build();
        let bears = bf(&s, P1, &GRIZZLY_BEARS);
        let s = resolve_top(&play(&s, P0, &WINTERS_REST, obj(bears)));
        assert!(s.object(bears).unwrap().tapped);
        let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Upkeep);
        s.object(bears).unwrap().tapped
    };
    assert!(on(SNOW_COVERED_ISLAND));
    // The Aura is snow itself, but isn't another one.
    assert!(!on(ISLAND));
}
