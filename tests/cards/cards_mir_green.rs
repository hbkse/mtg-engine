//! Mirage (MIR): green cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

#[test]
fn quirion_elves_taps_for_green_or_the_chosen_color() {
    let s = Scenario::new()
        .hand(P0, &[QUIRION_ELVES])
        .mana(P0, ManaType::Green, 2)
        .unknown_library(P0, 3)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_stack(&cast(&s, P0, &QUIRION_ELVES, vec![], Payment::from_pool()));
    // As it enters, a color is chosen: blue (index 1 in WUBRG).
    assert!(s.pending.is_some(), "a color is asked for");
    let s = option(&s, P0, 1);
    let elves = s.find_on_battlefield(P0, &QUIRION_ELVES).unwrap();
    assert!(s.stack.is_empty());
    // Summoning sick: the Elves entered this turn.
    assert!(
        apply(
            &s,
            GameAction::activate(P0, elves, 1).build(),
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let green = act(&s, GameAction::activate(P0, elves, 1).build());
    assert_eq!(green.player(P0).mana_pool.get(ManaType::Green), 1);
    let chosen = act(&s, GameAction::activate(P0, elves, 2).build());
    assert_eq!(chosen.player(P0).mana_pool.get(ManaType::Blue), 1);
    assert_eq!(chosen.player(P0).mana_pool.get(ManaType::Green), 0);
}

#[test]
fn barbed_foliage_takes_flanking_and_hurts_a_flyerless_attacker() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[BENALISH_CAVALRY, WIND_DRAKE])
        .battlefield(P1, &[BARBED_FOLIAGE])
        .build();
    let knight = s.find_on_battlefield(P0, &BENALISH_CAVALRY).unwrap();
    let drake = s.find_on_battlefield(P0, &WIND_DRAKE).unwrap();
    let flanks = |s: &GameState| {
        s.abilities_of(knight)
            .iter()
            .any(|a| KeywordAbility::Flanking.is(a))
    };
    assert!(flanks(&s));
    let s = attack(&s, P0, &[knight, drake], P1);
    assert_eq!(s.stack.len(), 3);
    let s = resolve_stack(&s);
    assert!(!flanks(&s));
    assert_eq!(s.object(knight).unwrap().damage, 1);
    assert_eq!(s.object(drake).unwrap().damage, 0);
}

/// Cycle of Life: the creature you cast this turn is 0/1 until your next
/// upkeep, then gets a +1/+1 counter; one you didn't cast can't be chosen.
#[test]
fn cycle_of_life_shrinks_then_grows_a_creature() {
    let s = pool_for(Scenario::new(), P0, "{G}{G}")
        .battlefield(P0, &[CYCLE_OF_LIFE, HILL_GIANT])
        .hand(P0, &[GRIZZLY_BEARS])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    let cycle = s.find_on_battlefield(P0, &CYCLE_OF_LIFE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let go = |t| {
        activate(
            &s,
            P0,
            cycle,
            0,
            vec![Target::Object(t)],
            Payment::default(),
        )
    };
    assert!(go(giant).is_err());
    let s = go(bears).unwrap();
    assert!(s.find_in_hand(P0, &CYCLE_OF_LIFE).is_some());
    let s = resolve_top(&s);
    let size = |s: &GameState| (s.power(bears), s.toughness(bears));
    assert_eq!(size(&s), (Some(0), Some(1)));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::End);
    assert_eq!(size(&s), (Some(0), Some(1)));
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(size(&s), (Some(2), Some(2)));
    assert_eq!(size(&resolve_top(&s)), (Some(3), Some(3)));
}

/// Hall of Gemstone: the player whose upkeep it is chooses; until end of
/// turn every land makes that color instead of another color, colorless mana
/// unchanged.
#[test]
fn hall_of_gemstone_makes_lands_give_the_chosen_color() {
    let s = Scenario::new()
        .battlefield(P0, &[HALL_OF_GEMSTONE, FOREST, STRIP_MINE])
        .battlefield(P1, &[MOUNTAIN])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let s = advance_until(&s, |s| s.turn.number == 2 && !s.stack.is_empty());
    let s = option(&resolve_top(&s), P1, 1);
    let mana = |s: &GameState, p, card: &OracleId, m| {
        let land = s.find_on_battlefield(p, card).unwrap();
        activate(s, p, land, 0, vec![], Payment::default())
            .unwrap()
            .player(p)
            .mana_pool
            .get(m)
    };
    assert_eq!(mana(&s, P1, &MOUNTAIN, ManaType::Blue), 1);
    let s = act(&s, GameAction::pass(P1));
    assert_eq!(mana(&s, P0, &FOREST, ManaType::Blue), 1);
    assert_eq!(mana(&s, P0, &STRIP_MINE, ManaType::Colorless), 1);
    let s = advance_until(&s, |s| s.turn.number == 3 && s.turn.step == Step::Upkeep);
    assert_eq!(
        mana(&s, P0, &FOREST, ManaType::Green),
        1,
        "a new choice is due"
    );
}

/// Mindbender Spores: the creature it blocks gets four fungus counters,
/// doesn't untap while it has one, and loses one each of its controller's
/// upkeeps, whether or not the Spores live.
#[test]
fn mindbender_spores_holds_down_what_it_blocks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[MINDBENDER_SPORES])
        .unknown_library(P0, 20)
        .unknown_library(P1, 20)
        .build();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let spores = s.find_on_battlefield(P1, &MINDBENDER_SPORES).unwrap();
    let s = block(
        &to_declare_blockers(&attack(&s, P0, &[giant], P1)),
        P1,
        spores,
        giant,
    );
    let s = resolve_top(&s);
    let fungus = |s: &GameState| {
        let counters = &s.object(giant).unwrap().counters;
        counters
            .get(&CounterKind::Named("fungus".into()))
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(fungus(&s), 4);
    let mut s = s;
    for left in [3, 2, 1, 0] {
        let turn = s.turn.number + 2 - (s.turn.number + 1) % 2;
        s = advance_until(&s, |s| {
            s.turn.number >= turn && s.turn.step == Step::Draw && s.turn.active_player == P0
        });
        assert_eq!(fungus(&s), left);
        assert!(s.object(giant).unwrap().tapped);
        s = advance_until(&s, |s| s.turn.step == Step::End);
    }
    let s = advance_until(&s, |s| {
        s.turn.active_player == P0 && s.turn.step == Step::Draw
    });
    assert!(!s.object(giant).unwrap().tapped);
}

/// Natural Balance: six lands go down to five, their controller choosing;
/// a player with fewer than five may fetch basics to make five, finding
/// fewer if they like; five are left alone.
#[test]
fn natural_balance_evens_out_the_lands() {
    let s = pool_for(Scenario::new(), P0, "{2}{G}{G}")
        .hand(P0, &[NATURAL_BALANCE])
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .library(P0, &[FOREST, ISLAND, SWAMP, CITY_OF_BRASS])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST, SWAMP, SWAMP])
        .library(P1, &[FOREST])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_BALANCE,
        vec![],
        Payment::from_pool(),
    ));
    let swamps: Vec<ObjectId> = s
        .permanents_controlled_by(P1)
        .into_iter()
        .filter(|id| s.object(*id).unwrap().card.name == "Swamp")
        .collect();
    let s = choose(&s, P1, swamps);
    let s = option(&s, P0, 1);
    let find = |c: &OracleId| find_in_library(&s, P0, c).unwrap();
    let too_many = vec![find(&FOREST), find(&ISLAND), find(&SWAMP)];
    let choosing = |objects| GameAction::ChooseObjects {
        player: P0,
        objects,
    };
    assert!(apply(&s, choosing(too_many), &ApplyFlags::NONE).is_err());
    assert!(apply(&s, choosing(vec![find(&CITY_OF_BRASS)]), &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![find(&ISLAND), find(&SWAMP)]);
    assert!(s.pending.is_none(), "the player with five isn't asked");
    assert_eq!(s.permanents_controlled_by(P0).len(), 5);
    assert_eq!(s.permanents_controlled_by(P1).len(), 5);
}

/// Preferred Selection: paying and sacrificing it puts one of the top two
/// cards into your hand; otherwise one goes to the bottom.
#[test]
fn preferred_selection_picks_one_of_two() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::End)
        .turn(2)
        .battlefield(P0, &[PREFERRED_SELECTION, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[SHOCK, HILL_GIANT, FOREST])
        .unknown_library(P1, 5)
        .build();
    let s = resolve_top(&advance_until(&s, |s| {
        s.turn.number == 3 && !s.stack.is_empty()
    }));
    let giant = s.player(P0).library[1];
    let lands = s.permanents_controlled_by(P0)[1..].to_vec();
    let enchantment = s.find_on_battlefield(P0, &PREFERRED_SELECTION).unwrap();
    let paid = pay(
        &s,
        P0,
        Some(Payment {
            additional: vec![AdditionalCost::Sacrifice(enchantment)],
            ..Payment::tap(&lands)
        }),
    );
    let paid = choose(&paid, P0, vec![giant]);
    assert!(paid.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(paid.find_in_graveyard(P0, &PREFERRED_SELECTION).is_some());
    let not = choose(&pay(&s, P0, None), P0, vec![giant]);
    assert_eq!(
        not.player(P0).library.last(),
        Some(&not.player(P0).library[2])
    );
    assert_eq!(
        not.object(not.player(P0).library[2]).unwrap().card.name,
        "Hill Giant"
    );
    assert!(not.find_on_battlefield(P0, &PREFERRED_SELECTION).is_some());
}

/// Sabertooth Cobra: a poison counter at once, and another at the player's
/// next upkeep unless they pay {2} before it, even with the Cobra gone.
#[test]
fn sabertooth_cobra_poisons_twice() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[SABERTOOTH_COBRA])
        .battlefield(P1, &[FOREST, FOREST])
        .unknown_library(P0, 9)
        .unknown_library(P1, 9)
        .build();
    let cobra = s.find_on_battlefield(P0, &SABERTOOTH_COBRA).unwrap();
    let s = resolve_stack(&hit_unblocked(&s, cobra));
    let poison = |s: &GameState| {
        s.player(P1)
            .counters
            .get(&CounterKind::poison())
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(poison(&s), 1);
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    assert_eq!(poison(&s), 2);
}

/// Seeds of Innocence: every artifact is destroyed, no regeneration, and
/// each one's controller gains its mana value.
#[test]
fn seeds_of_innocence_pays_each_controller() {
    let s = pool_for(Scenario::new(), P0, "{1}{G}{G}")
        .hand(P0, &[SEEDS_OF_INNOCENCE])
        .battlefield(P0, &[SOL_RING])
        .battlefield(
            P1,
            &[SOL_RING, UNERRING_SLING, GRIZZLY_BEARS, DARKSTEEL_MYR],
        )
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SEEDS_OF_INNOCENCE,
        vec![],
        Payment::from_pool(),
    ));
    // The indestructible one stays, and still counts: it says "each of
    // those artifacts", not "destroyed this way".
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 27));
    assert_eq!(s.permanents_controlled_by(P1).len(), 2);
}

/// Tropical Storm: X to fliers and 1 more to blue creatures, flying or not.
#[test]
fn tropical_storm_drenches_blue_creatures() {
    let s = pool_for(Scenario::new(), P0, "{2}{G}")
        .hand(P0, &[TROPICAL_STORM])
        .battlefield(
            P1,
            &[AIR_ELEMENTAL, SERRA_ANGEL, HILL_GIANT, HAKIM_LOREWEAVER],
        )
        .battlefield(P0, &[TOLARIAN_ENTRANCER])
        .build();
    let ids = s.permanents_controlled_by(P1);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &TROPICAL_STORM,
        vec![],
        2,
        Payment::from_pool(),
    ));
    let damage: Vec<i32> = ids.iter().map(|id| s.object(*id).unwrap().damage).collect();
    assert_eq!(damage, [3, 2, 0, 3]);
    assert!(
        s.find_on_battlefield(P0, &TOLARIAN_ENTRANCER).is_none(),
        "a blue 1/1 on the ground takes 1"
    );
}

/// Natural Balance: the lands both players find enter at the same time
/// (rules 101.4, 608.2e).
#[test]
fn natural_balance_puts_every_land_found_at_once() {
    let s = pool_for(Scenario::new(), P0, "{2}{G}{G}")
        .hand(P0, &[NATURAL_BALANCE])
        .library(P0, &[FOREST])
        .library(P1, &[ISLAND])
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &NATURAL_BALANCE,
        vec![],
        Payment::from_pool(),
    ));
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let s = choose(&option(&s, P0, 1), P0, vec![forest]);
    assert!(s.permanents_controlled_by(P0).is_empty());
    let s = choose(&option(&s, P1, 1), P1, vec![island]);
    assert_eq!(s.permanents_controlled_by(P0).len(), 1);
    assert_eq!(s.permanents_controlled_by(P1).len(), 1);
}
