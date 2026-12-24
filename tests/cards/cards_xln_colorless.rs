//! Behaviour tests for Ixalan (XLN) colorless cards and lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn count_named(s: &GameState, player: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == player && o.card.name == name)
        .count()
}

fn crew(s: &GameState, vehicle: ObjectId, tapped: &[ObjectId]) -> Result<GameState, InvalidAction> {
    let i = ability_index(s, vehicle, "Crew");
    activate(
        s,
        P0,
        vehicle,
        i,
        vec![],
        Payment {
            additional: vec![AdditionalCost::Tap(tapped.to_vec())],
            ..Payment::from_pool()
        },
    )
}

/// Gilded Sentinel is a 3/3 Golem artifact creature.
#[test]
fn gilded_sentinel_is_an_artifact_creature() {
    let s = Scenario::new().battlefield(P0, &[GILDED_SENTINEL]).build();
    let g = s.find_on_battlefield(P0, &GILDED_SENTINEL).unwrap();
    assert_eq!((s.power(g), s.toughness(g)), (Some(3), Some(3)));
    assert!(s.is_creature(g));
}

/// Cobbled Wings: equip {1} grants flying.
#[test]
fn cobbled_wings_grants_flying() {
    let s = Scenario::new()
        .battlefield(P0, &[COBBLED_WINGS, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let wings = s.find_on_battlefield(P0, &COBBLED_WINGS).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, wings, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            wings,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Dowsing Dagger: the opponent gets two Plants as it enters.
#[test]
fn dowsing_dagger_gives_the_opponent_plants() {
    let s = Scenario::new()
        .hand(P0, &[DOWSING_DAGGER_LOST_VALE])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &DOWSING_DAGGER_LOST_VALE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!(count_named(&s, P1, "Plant Token"), 2);
    let plant = s.find_on_battlefield_named(P1, "Plant Token").unwrap();
    assert!(s.has_keyword(plant, Keyword::Defender));
}

/// Dowsing Dagger: +2/+1 for the equipped creature; combat damage to a
/// player may transform it into Lost Vale, which makes three mana of one
/// color.
#[test]
fn dowsing_dagger_transforms_into_lost_vale() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &DOWSING_DAGGER_LOST_VALE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let dagger = s
        .find_on_battlefield(P0, &DOWSING_DAGGER_LOST_VALE)
        .unwrap();
    assert_eq!((s.power(bears), s.toughness(bears)), (Some(4), Some(3)));
    let hit = hit_unblocked(&s, bears);
    let yes = option(&resolve_top(&hit), P0, 1);
    assert_eq!(face_name(&yes, dagger), "Lost Vale");
    let no = option(&resolve_top(&hit), P0, 0);
    assert_eq!(face_name(&no, dagger), "Dowsing Dagger");

    let vale = Scenario::new()
        .battlefield_transformed(P0, &[DOWSING_DAGGER_LOST_VALE])
        .build();
    let land = vale
        .find_on_battlefield(P0, &DOWSING_DAGGER_LOST_VALE)
        .unwrap();
    let mana = activate_for_mana(&vale, P0, land, 0, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Blue), 3);
}

/// Dusk Legion Dreadnought: crewed with power 2 it's a 4/6 vigilance
/// artifact creature.
#[test]
fn dusk_legion_dreadnought_crews() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                DUSK_LEGION_DREADNOUGHT,
                GRIZZLY_BEARS,
                SKYBLADE_OF_THE_LEGION,
            ],
        )
        .build();
    let ship = s.find_on_battlefield(P0, &DUSK_LEGION_DREADNOUGHT).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let skyblade = s.find_on_battlefield(P0, &SKYBLADE_OF_THE_LEGION).unwrap();
    assert!(!s.is_creature(ship));
    assert!(crew(&s, ship, &[skyblade]).is_err(), "power 1 isn't crew 2");
    let s = resolve_top(&crew(&s, ship, &[bears]).unwrap());
    assert!(s.is_creature(ship));
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(6)));
    assert!(s.has_keyword(ship, Keyword::Vigilance));
}

/// Elaborate Firecannon: doesn't untap normally; {4},{T} for 2 damage;
/// discarding at upkeep untaps it.
#[test]
fn elaborate_firecannon_shoots_and_untaps_for_a_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[ELABORATE_FIRECANNON])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let cannon = s.find_on_battlefield(P0, &ELABORATE_FIRECANNON).unwrap();
    let i = ability_index(&s, cannon, "2 damage");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            cannon,
            i,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 18);
    assert!(s.object(cannon).unwrap().tapped);

    let upkeep = |hand: &[OracleId]| {
        let s = Scenario::new()
            .battlefield_tapped(P0, &[ELABORATE_FIRECANNON])
            .hand(P0, hand)
            .unknown_library(P0, 10)
            .unknown_library(P1, 10)
            .build();
        let s = advance_until(&s, |s| {
            s.turn.active_player == P0 && s.turn.step == Step::Upkeep && !s.stack.is_empty()
        });
        let id = s.find_on_battlefield(P0, &ELABORATE_FIRECANNON).unwrap();
        (resolve_top(&s), id)
    };
    let (s, id) = upkeep(&[FOREST]);
    assert!(
        s.object(id).unwrap().tapped,
        "still tapped after the untap step"
    );
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let paid = choose(&s, P0, vec![forest]);
    assert!(!paid.object(id).unwrap().tapped);
    let declined = choose(&s, P0, vec![]);
    assert!(declined.object(id).unwrap().tapped);
}

/// Fell Flagship: Pirates get +1/+0; crewed and dealing combat damage, the
/// player discards.
#[test]
fn fell_flagship_boosts_pirates_and_makes_them_discard() {
    let s = Scenario::new()
        .battlefield(P0, &[FELL_FLAGSHIP, SAILOR_OF_MEANS, HILL_GIANT])
        .hand(P1, &[FOREST])
        .build();
    let ship = s.find_on_battlefield(P0, &FELL_FLAGSHIP).unwrap();
    let sailor = s.find_on_battlefield(P0, &SAILOR_OF_MEANS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert_eq!(s.power(sailor), Some(2), "a Pirate");
    assert_eq!(s.power(giant), Some(3), "not a Pirate");
    let s = resolve_top(&crew(&s, ship, &[giant]).unwrap());
    assert_eq!(s.power(ship), Some(3));
    let s = hit_unblocked(&s, ship);
    let s = resolve_top(&s);
    assert!(s.find_in_graveyard(P1, &FOREST).is_some());
}

/// Hierophant's Chalice: drains 1 as it enters; taps for {C}.
#[test]
fn hierophants_chalice_drains_and_taps() {
    let s = Scenario::new()
        .hand(P0, &[HIEROPHANTS_CHALICE])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &HIEROPHANTS_CHALICE,
        vec![],
        Payment::from_pool(),
    ));
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Player(P1)]));
    assert_eq!((s.player(P0).life, s.player(P1).life), (21, 19));
    let chalice = s.find_on_battlefield(P0, &HIEROPHANTS_CHALICE).unwrap();
    let mana = activate(&s, P0, chalice, 1, vec![], Payment::default()).unwrap();
    assert_eq!(mana.player(P0).mana_pool.get(ManaType::Colorless), 1);
}

/// Pillar of Origins and Unclaimed Territory: the chosen type's mana can
/// cast only creature spells of that type.
#[test]
fn creature_type_mana_sources_are_restricted() {
    // Pillar: cast it, name Bear; its mana (with one colorless) casts
    // Grizzly Bears but can't pay for Savannah Lions.
    let s = Scenario::new()
        .hand(P0, &[PILLAR_OF_ORIGINS, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &PILLAR_OF_ORIGINS,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    let pillar = s.find_on_battlefield(P0, &PILLAR_OF_ORIGINS).unwrap();
    // Ability 0 is the "as enters" choice, 1 the mana ability.
    let s = activate_for_mana(&s, P0, pillar, 1, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err(),
        "not a Bear"
    );
    let bears = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());

    // Unclaimed Territory: the same; its other ability taps for {C}.
    let s = Scenario::new()
        .hand(P0, &[UNCLAIMED_TERRITORY, GRIZZLY_BEARS, SAVANNAH_LIONS])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = play_land(&s, P0, &UNCLAIMED_TERRITORY);
    let s = name(&s, P0, "Bear");
    let land = s.find_on_battlefield(P0, &UNCLAIMED_TERRITORY).unwrap();
    let colorless = activate(&s, P0, land, 1, vec![], Payment::default()).unwrap();
    assert_eq!(colorless.player(P0).mana_pool.get(ManaType::Colorless), 2);
    let s = activate_for_mana(&s, P0, land, 2, Payment::default(), ManaType::Green).unwrap();
    assert!(
        try_cast(&s, P0, &SAVANNAH_LIONS, vec![], Payment::from_pool()).is_err(),
        "not a Bear"
    );
    let bears = resolve_top(&cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool()));
    assert!(bears.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
}

/// Primal Amulet: instants and sorceries cost {1} less; the fourth charge
/// counter lets you transform it.
#[test]
fn primal_amulet_discounts_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[PRIMAL_AMULET_PRIMAL_WELLSPRING])
        .counters(
            P0,
            &PRIMAL_AMULET_PRIMAL_WELLSPRING,
            CounterKind::Named("charge".into()),
            3,
        )
        .hand(P0, &[LIGHTNING_STRIKE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    let amulet = s
        .find_on_battlefield(P0, &PRIMAL_AMULET_PRIMAL_WELLSPRING)
        .unwrap();
    // A creature spell: no discount, no counter.
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.stack.len(), 1);
    // {1}{R} Lightning Strike costs {R}.
    let s = cast(
        &s,
        P0,
        &LIGHTNING_STRIKE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    let yes = option(&resolve_top(&s), P0, 1);
    assert_eq!(face_name(&yes, amulet), "Primal Wellspring");
    let no = option(&resolve_top(&s), P0, 0);
    assert_eq!(face_name(&no, amulet), "Primal Amulet");
}

/// Primal Wellspring: taps for any color; the mana copies the instant or
/// sorcery it pays for.
#[test]
fn primal_wellspring_copies_a_spell() {
    let s = Scenario::new()
        .battlefield_transformed(P0, &[PRIMAL_AMULET_PRIMAL_WELLSPRING])
        .hand(P0, &[UNFRIENDLY_FIRE])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let well = s
        .find_on_battlefield(P0, &PRIMAL_AMULET_PRIMAL_WELLSPRING)
        .unwrap();
    let s = activate_for_mana(&s, P0, well, 0, Payment::default(), ManaType::Red).unwrap();
    let s = cast(
        &s,
        P0,
        &UNFRIENDLY_FIRE,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    // The copy trigger sits above the spell: resolve it, keeping the target.
    assert_eq!(s.stack.len(), 2);
    let s = resolve_top(&s);
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&resolve_top(&s));
    assert_eq!(s.player(P1).life, 12, "the spell and its copy");
}

/// Prying Blade: +1/+0 and a Treasure on combat damage to a player.
#[test]
fn prying_blade_makes_treasures() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &PRYING_BLADE, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(s.power(bears), Some(3));
    let s = resolve_top(&hit_unblocked(&s, bears));
    assert_eq!(count_named(&s, P0, "Treasure Token"), 1);
}

/// Sentinel Totem: scry 1 when it enters; exile it to exile all graveyards.
#[test]
fn sentinel_totem_exiles_graveyards() {
    let s = Scenario::new()
        .hand(P0, &[SENTINEL_TOTEM])
        .graveyard(P0, &[FOREST])
        .graveyard(P1, &[ISLAND])
        .library(P0, &[SWAMP])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SENTINEL_TOTEM,
        vec![],
        Payment::from_pool(),
    )));
    let s = keep_all(&s);
    let totem = s.find_on_battlefield(P0, &SENTINEL_TOTEM).unwrap();
    let i = ability_index(&s, totem, "Exile all graveyards");
    let s = resolve_top(&activate(&s, P0, totem, i, vec![], Payment::default()).unwrap());
    assert!(s.player(P0).graveyard.is_empty());
    assert!(s.player(P1).graveyard.is_empty());
    assert!(s.find_on_battlefield(P0, &SENTINEL_TOTEM).is_none());
}

/// Shadowed Caravel: grows when a creature of yours explores, once it's
/// crewed it's 3/3.
#[test]
fn shadowed_caravel_grows_when_a_creature_explores() {
    let s = Scenario::new()
        .battlefield(P0, &[SHADOWED_CARAVEL, HILL_GIANT])
        .hand(P0, &[SEEKERS_SQUIRE])
        .library(P0, &[FOREST])
        .mana(P0, ManaType::Black, 2)
        .build();
    let ship = s.find_on_battlefield(P0, &SHADOWED_CARAVEL).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = resolve_top(&resolve_top(&cast(
        &s,
        P0,
        &SEEKERS_SQUIRE,
        vec![],
        Payment::from_pool(),
    )));
    let s = resolve_top(&s);
    let s = resolve_top(&crew(&s, ship, &[giant]).unwrap());
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(3), Some(3)));
}

/// Sleek Schooner: crew 1 makes it a 4/3.
#[test]
fn sleek_schooner_crews_with_one_power() {
    let s = Scenario::new()
        .battlefield(P0, &[SLEEK_SCHOONER, SKYBLADE_OF_THE_LEGION])
        .build();
    let ship = s.find_on_battlefield(P0, &SLEEK_SCHOONER).unwrap();
    let crewmate = s.find_on_battlefield(P0, &SKYBLADE_OF_THE_LEGION).unwrap();
    let s = resolve_top(&crew(&s, ship, &[crewmate]).unwrap());
    assert_eq!((s.power(ship), s.toughness(ship)), (Some(4), Some(3)));
}

/// Thaumatic Compass: fetches a basic land; with seven lands it transforms
/// at the end step, and Spires of Orazca removes an attacker from combat.
#[test]
fn thaumatic_compass_fetches_and_transforms() {
    let s = Scenario::new()
        .battlefield(P0, &[THAUMATIC_COMPASS_SPIRES_OF_ORAZCA])
        .library(P0, &[GRIZZLY_BEARS, FOREST])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let compass = s
        .find_on_battlefield(P0, &THAUMATIC_COMPASS_SPIRES_OF_ORAZCA)
        .unwrap();
    let i = ability_index(&s, compass, "Search your library");
    let s = resolve_top(&activate(&s, P0, compass, i, vec![], Payment::from_pool()).unwrap());
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.find_in_hand(P0, &FOREST).is_some());

    let end = |lands: usize| {
        let mut b = vec![THAUMATIC_COMPASS_SPIRES_OF_ORAZCA];
        b.extend(vec![FOREST; lands]);
        let s = Scenario::new().battlefield(P0, &b).build();
        let compass = s
            .find_on_battlefield(P0, &THAUMATIC_COMPASS_SPIRES_OF_ORAZCA)
            .unwrap();
        let s = advance_until(&s, |s| s.turn.step == Step::End && s.priority.is_some());
        (face_name(&resolve_top(&s), compass), s.stack.len())
    };
    assert_eq!(end(7).1, 1);
    assert_eq!(end(6).1, 0);
    assert_eq!(end(7).0, "Spires of Orazca");

    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield_transformed(P1, &[THAUMATIC_COMPASS_SPIRES_OF_ORAZCA])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let spires = s
        .find_on_battlefield(P1, &THAUMATIC_COMPASS_SPIRES_OF_ORAZCA)
        .unwrap();
    let s = attack(&s, P0, &[bears], P1);
    let s = act(&s, GameAction::pass(P0));
    let i = ability_index(&s, spires, "Untap target attacking creature");
    let s = resolve_top(
        &activate(
            &s,
            P1,
            spires,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P1).life, 20, "removed from combat");
}

/// Vanquisher's Banner: the chosen type gets +1/+1 and draws when cast.
#[test]
fn vanquishers_banner_rewards_the_chosen_type() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, SAVANNAH_LIONS])
        .hand(P0, &[VANQUISHERS_BANNER, GRIZZLY_BEARS, BISHOPS_SOLDIER])
        .library(P0, &[FOREST, FOREST])
        .mana(P0, ManaType::Colorless, 5)
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let lions = s.find_on_battlefield(P0, &SAVANNAH_LIONS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VANQUISHERS_BANNER,
        vec![],
        Payment::from_pool(),
    ));
    let s = name(&s, P0, "Bear");
    assert_eq!(s.power(bears), Some(3));
    assert_eq!(s.power(lions), Some(2));
    // A Vampire spell doesn't draw; a Bear spell does.
    let vampire = cast(&s, P0, &BISHOPS_SOLDIER, vec![], Payment::from_pool());
    assert_eq!(vampire.stack.len(), 1);
    let bear = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bear.stack.len(), 2);
    let bear = resolve_top(&bear);
    assert!(bear.find_in_hand(P0, &FOREST).is_some());
}

/// Field of Ruin: both players search, in turn order, and the lands enter
/// at the same time (rules 101.4, 608.2e, 701.23i).
#[test]
fn field_of_ruin_fetches_for_both_players_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[FIELD_OF_RUIN])
        .battlefield(P1, &[FIELD_OF_RUIN])
        .library(P0, &[FOREST, SHOCK])
        .library(P1, &[ISLAND, SHOCK])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let theirs = bf(&s, P1, &FIELD_OF_RUIN);
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let island = find_in_library(&s, P1, &ISLAND).unwrap();
    let field = bf(&s, P0, &FIELD_OF_RUIN);
    let i = ability_index(&s, field, "Destroy target nonbasic land");
    let on = vec![Target::Object(theirs)];
    let s = resolve_top(&activate(&s, P0, field, i, on, Payment::from_pool()).unwrap());
    assert!(s.permanents_controlled_by(P1).is_empty());
    let s = choose(&s, P0, vec![forest]);
    assert!(s.permanents_controlled_by(P0).is_empty());
    assert!(!log_names(&s, P1, "Forest"));
    let s = choose(&s, P1, vec![island]);
    for (p, land) in [(P0, FOREST), (P1, ISLAND)] {
        assert!(!s.object(bf(&s, p, &land)).unwrap().tapped);
    }
}
