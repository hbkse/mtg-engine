//! Behaviour tests for the green Planeshift (PLS) cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

fn colours_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn magnigoth_treefolk_has_landwalk_of_each_basic_land_type_you_control() {
    let blockable = |mine: &[OracleId], theirs: &[OracleId]| {
        let s = Scenario::new()
            .step(Step::DeclareAttackers)
            .battlefield(P0, &[MAGNIGOTH_TREEFOLK])
            .battlefield(P0, mine)
            .battlefield(P1, &[GRIZZLY_BEARS])
            .battlefield(P1, theirs)
            .build();
        let treefolk = colours_on(&s, P0, &MAGNIGOTH_TREEFOLK);
        let bears = colours_on(&s, P1, &GRIZZLY_BEARS);
        let s = to_declare_blockers(&attack(&s, P0, &[treefolk], P1));
        try_declare_blocks(&s, P1, &[(bears, treefolk)]).is_ok()
    };
    assert!(blockable(&[], &[FOREST, ISLAND]));
    assert!(!blockable(&[FOREST], &[FOREST]));
    assert!(blockable(&[FOREST], &[ISLAND, PLAINS]));
    // A dual land has both types, on either side.
    assert!(!blockable(&[TAIGA], &[MOUNTAIN]));
    assert!(!blockable(&[SWAMP, PLAINS, FOREST], &[TAIGA]));
}

fn on_battlefield(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn to_blockers(s: &GameState) -> GameState {
    advance_until(s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    })
}

fn after_combat(s: &GameState) -> GameState {
    advance_until(s, |s| s.turn.step == Step::EndOfCombat)
}

fn lands_of(s: &GameState, p: PlayerId) -> Vec<ObjectId> {
    s.battlefield
        .iter()
        .copied()
        .filter(|id| s.object(*id).unwrap().controller == p)
        .filter(|id| s.characteristics(*id).unwrap().is_land())
        .collect()
}

#[test]
fn mirrorwood_treefolk_sends_all_the_blockers_damage_elsewhere() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MIRRORWOOD_TREEFOLK, PLAINS, MOUNTAIN, FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .build();
    let tree = on_battlefield(&s, P0, &MIRRORWOOD_TREEFOLK);
    let s = to_blockers(&attack(&s, P0, &[tree], P1));
    let blocks = [GRIZZLY_BEARS, HILL_GIANT]
        .map(|c| BlockDeclaration {
            blocker: on_battlefield(&s, P1, &c),
            attacker: tree,
        })
        .to_vec();
    let s = act(&s, GameAction::declare_blockers(P1, blocks).build());
    let i = ability_index(&s, tree, "The next time");
    let mana = Payment::tap(&lands_of(&s, P0));
    let t = vec![Target::Player(P1)];
    let s = resolve_top(&activate(&s, P0, tree, i, t, mana).unwrap());
    let s = after_combat(&s);
    assert_eq!(s.object(tree).unwrap().damage, 0);
    assert_eq!(s.player(P1).life, 15);
}

#[test]
fn mirrorwood_treefolk_takes_it_if_the_target_is_gone() {
    let s = Scenario::new()
        .battlefield(P0, &[MIRRORWOOD_TREEFOLK])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[SHOCK, LIGHTNING_BOLT])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Colorless, 2)
        .mana(P0, ManaType::Red, 3)
        .build();
    let tree = on_battlefield(&s, P0, &MIRRORWOOD_TREEFOLK);
    let bears = Target::Object(on_battlefield(&s, P1, &GRIZZLY_BEARS));
    let i = ability_index(&s, tree, "The next time");
    let mana = Payment::from_pool();
    let s = resolve_top(&activate(&s, P0, tree, i, vec![bears], mana).unwrap());
    let s = resolve_top(&cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![bears],
        Payment::from_pool(),
    ));
    let t = vec![Target::Object(tree)];
    let s = resolve_top(&cast(&s, P0, &SHOCK, t, Payment::from_pool()));
    assert_eq!(s.object(tree).unwrap().damage, 2);
}

fn cards_13_bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn cards_13_pt(s: &GameState, id: ObjectId) -> (i32, i32) {
    (s.power(id).unwrap(), s.toughness(id).unwrap())
}

fn cards_13_attack(s: &GameState, attacker: ObjectId, player: PlayerId) -> GameState {
    let defender = if player == P0 { P1 } else { P0 };
    attack(s, player, &[attacker], defender)
}

#[test]
fn amphibious_kavu_grows_once_when_blocked_by_blue_or_black() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AMPHIBIOUS_KAVU])
        .battlefield(P1, &[MERFOLK_SPY, SCATHE_ZOMBIES, GRIZZLY_BEARS])
        .build();
    let kavu = cards_13_bf(&s, P0, &AMPHIBIOUS_KAVU);
    let s = to_declare_blockers(&cards_13_attack(&s, kavu, P0));
    let blocks = |ids: &[&OracleId]| {
        let blockers = ids
            .iter()
            .map(|c| BlockDeclaration {
                blocker: cards_13_bf(&s, P1, c),
                attacker: kavu,
            })
            .collect();
        act(&s, GameAction::declare_blockers(P1, blockers).build())
    };
    let green = blocks(&[&GRIZZLY_BEARS]);
    assert!(green.stack.is_empty());
    // Blue and black blockers together: one trigger, one +3/+3.
    let both = blocks(&[&MERFOLK_SPY, &SCATHE_ZOMBIES]);
    assert_eq!(both.stack.len(), 1);
    assert_eq!(cards_13_pt(&resolve_top(&both), kavu), (5, 5));
}

#[test]
fn amphibious_kavu_grows_when_it_blocks_a_black_creature() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[AMPHIBIOUS_KAVU])
        .battlefield(P1, &[SCATHE_ZOMBIES])
        .build();
    let kavu = cards_13_bf(&s, P0, &AMPHIBIOUS_KAVU);
    let zombies = cards_13_bf(&s, P1, &SCATHE_ZOMBIES);
    let s = to_declare_blockers(&cards_13_attack(&s, zombies, P1));
    let s = resolve_top(&block(&s, P0, kavu, zombies));
    assert_eq!(cards_13_pt(&s, kavu), (5, 5));
}

#[test]
fn falling_timber_prevents_combat_damage_of_one_or_two_creatures() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .hand(P0, &[FALLING_TIMBER])
        .mana(P0, ManaType::Green, 3)
        .build();
    let bears = cards_13_bf(&s, P1, &GRIZZLY_BEARS);
    let giant = cards_13_bf(&s, P1, &HILL_GIANT);
    let forest = cards_13_bf(&s, P0, &FOREST);
    let s = attack(&s, P1, &[bears, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let both = vec![Target::Object(bears), Target::Object(giant)];
    let kick = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(forest),
        ],
        ..Payment::from_pool()
    };
    // No second target unless kicked, and "another" one must differ.
    assert!(try_cast(&s, P0, &FALLING_TIMBER, both.clone(), Payment::from_pool()).is_err());
    let twice = vec![Target::Object(bears), Target::Object(bears)];
    assert!(try_cast(&s, P0, &FALLING_TIMBER, twice, kick.clone()).is_err());

    let end = |s: &GameState| advance_until(s, |s| s.turn.step == Step::EndOfCombat);
    let plain = cast(
        &s,
        P0,
        &FALLING_TIMBER,
        vec![Target::Object(giant)],
        Payment::from_pool(),
    );
    let plain = end(&resolve_top(&plain));
    assert_eq!(plain.player(P0).life, 18);
    assert!(plain.find_on_battlefield(P0, &FOREST).is_some());

    let kicked = resolve_top(&cast(&s, P0, &FALLING_TIMBER, both, kick));
    assert!(kicked.find_in_graveyard(P0, &FOREST).is_some());
    assert_eq!(end(&kicked).player(P0).life, 20);
}

#[test]
fn multanis_harmony_gives_the_creature_a_mana_ability() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[MULTANIS_HARMONY])
        .mana(P0, ManaType::Green, 1)
        .build();
    let bears = cards_13_bf(&s, P0, &GRIZZLY_BEARS);
    let s = resolve_top(&cast(
        &s,
        P0,
        &MULTANIS_HARMONY,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    let index = s.characteristics(bears).unwrap().abilities.len() - 1;
    let s = activate_for_mana(&s, P0, bears, index, Payment::default(), ManaType::Blue).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Blue), 1);
}

#[test]
fn nemata_makes_saprolings_and_sacrifices_them_to_pump_all_saprolings() {
    let other = CardDefinition::creature(
        OracleId::new("test-sap"),
        "Test Saproling",
        "{G}",
        &["Saproling"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[NEMATA_GROVE_GUARDIAN])
        .permanent(P1, other)
        .mana(P0, ManaType::Green, 6)
        .build();
    let nemata = cards_13_bf(&s, P0, &NEMATA_GROVE_GUARDIAN);
    let theirs = cards_13_bf(&s, P1, &OracleId::new("test-sap"));
    let make = ability_index(&s, nemata, "Create a 1/1");
    let pump = ability_index(&s, nemata, "Saproling creatures get");
    // Nemata isn't a Saproling.
    assert!(activate(&s, P0, nemata, pump, vec![], Payment::default()).is_err());
    let mut s = s;
    for _ in 0..2 {
        s = resolve_top(&activate(&s, P0, nemata, make, vec![], Payment::from_pool()).unwrap());
    }
    let tokens: Vec<ObjectId> = s
        .battlefield
        .iter()
        .copied()
        .filter(|&o| o != theirs && s.characteristics(o).unwrap().has_subtype("Saproling"))
        .collect();
    assert_eq!(tokens.len(), 2);
    let pay = Payment {
        additional: vec![AdditionalCost::Sacrifice(tokens[0])],
        ..Payment::default()
    };
    let s = resolve_top(&activate(&s, P0, nemata, pump, vec![], pay).unwrap());
    assert_eq!(cards_13_pt(&s, tokens[1]), (2, 2));
    assert_eq!(cards_13_pt(&s, theirs), (2, 2));
    assert_eq!(cards_13_pt(&s, nemata), (4, 5));
}

#[test]
fn planeswalkers_favor_pumps_by_the_revealed_mana_value() {
    let sc = |hand: &[OracleId]| {
        Scenario::new()
            .battlefield(P0, &[PLANESWALKERS_FAVOR, GRIZZLY_BEARS])
            .hand(P1, hand)
            .mana(P0, ManaType::Green, 4)
            .build()
    };
    for (hand, expected) in [(&[HILL_GIANT][..], (6, 6)), (&[][..], (2, 2))] {
        let s = sc(hand);
        let favor = cards_13_bf(&s, P0, &PLANESWALKERS_FAVOR);
        let bears = cards_13_bf(&s, P0, &GRIZZLY_BEARS);
        let me = vec![Target::Player(P0), Target::Object(bears)];
        assert!(activate(&s, P0, favor, 0, me, Payment::from_pool()).is_err());
        let targets = vec![Target::Player(P1), Target::Object(bears)];
        let s = resolve_top(&activate(&s, P0, favor, 0, targets, Payment::from_pool()).unwrap());
        assert_eq!(cards_13_pt(&s, bears), expected);
    }
}

#[test]
fn primal_growth_fetches_one_basic_land_or_two_when_kicked() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .hand(P0, &[PRIMAL_GROWTH])
        .library(P0, &[FOREST, MOUNTAIN, HILL_GIANT])
        .mana(P0, ManaType::Green, 3)
        .build();
    let forest = find_in_library(&s, P0, &FOREST).unwrap();
    let mountain = find_in_library(&s, P0, &MOUNTAIN).unwrap();
    let plain = resolve_top(&cast(&s, P0, &PRIMAL_GROWTH, vec![], Payment::from_pool()));
    assert!(
        apply(
            &plain,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest, mountain]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let one = choose(&plain, P0, vec![forest]);
    assert!(one.find_on_battlefield(P0, &FOREST).is_some());
    assert!(one.find_on_battlefield(P0, &MOUNTAIN).is_none());
    // Finding nothing is allowed.
    let none = choose(&plain, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());

    let bears = cards_13_bf(&s, P0, &GRIZZLY_BEARS);
    let kick = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(bears),
        ],
        ..Payment::from_pool()
    };
    let kicked = resolve_top(&cast(&s, P0, &PRIMAL_GROWTH, vec![], kick));
    assert!(kicked.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    let two = choose(&kicked, P0, vec![forest, mountain]);
    assert!(two.find_on_battlefield(P0, &FOREST).is_some());
    assert!(two.find_on_battlefield(P0, &MOUNTAIN).is_some());
}

#[test]
fn pygmy_kavu_draws_for_each_black_creature_opponents_control() {
    let s = Scenario::new()
        .battlefield(P0, &[SCATHE_ZOMBIES])
        .battlefield(P1, &[SCATHE_ZOMBIES, SCATHE_ZOMBIES, GRIZZLY_BEARS])
        .hand(P0, &[PYGMY_KAVU])
        .unknown_library(P0, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &PYGMY_KAVU, vec![], Payment::from_pool()));
    let s = resolve_top(&s);
    assert_eq!(s.player(P0).hand.len(), 2);
}

#[test]
fn quirion_explorer_makes_only_colours_an_opponents_land_could() {
    let s = Scenario::new()
        .battlefield(P0, &[QUIRION_EXPLORER, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .build();
    let explorer = cards_13_bf(&s, P0, &QUIRION_EXPLORER);
    let red = activate_for_mana(&s, P0, explorer, 0, Payment::default(), ManaType::Red).unwrap();
    assert_eq!(red.player(P0).mana_pool.get(ManaType::Red), 1);
    assert!(activate_for_mana(&s, P0, explorer, 0, Payment::default(), ManaType::Blue).is_err());
}

#[test]
fn root_greevil_destroys_every_enchantment_of_the_chosen_colour() {
    let s = Scenario::new()
        .battlefield(P0, &[ROOT_GREEVIL, CLOUD_COVER])
        .battlefield(P1, &[DESTRUCTIVE_FLOW])
        .mana(P0, ManaType::Green, 3)
        .build();
    let greevil = cards_13_bf(&s, P0, &ROOT_GREEVIL);
    let s = activate(&s, P0, greevil, 0, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &ROOT_GREEVIL).is_some());
    let s = resolve_top(&s);
    // Offered in WUBRG order: green is last.
    assert_prompt_readable("Root Greevil", &s);
    let s = option(&s, P0, 4);
    assert!(s.find_in_graveyard(P1, &DESTRUCTIVE_FLOW).is_some());
    assert!(s.find_on_battlefield(P0, &CLOUD_COVER).is_some());
}

#[test]
fn skyshroud_blessing_shrouds_all_lands_and_draws() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[MOUNTAIN, GRIZZLY_BEARS])
        .hand(P0, &[SKYSHROUD_BLESSING])
        .unknown_library(P0, 2)
        .mana(P0, ManaType::Green, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &SKYSHROUD_BLESSING,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(s.player(P0).hand.len(), 1);
    for (p, c) in [(P0, FOREST), (P1, MOUNTAIN)] {
        let land = cards_13_bf(&s, p, &c);
        assert!(s.has_keyword(land, Keyword::Shroud));
    }
    let bears = cards_13_bf(&s, P1, &GRIZZLY_BEARS);
    assert!(!s.has_keyword(bears, Keyword::Shroud));
}

#[test]
fn stone_kavu_pumps_with_red_and_white() {
    let s = Scenario::new()
        .battlefield(P0, &[STONE_KAVU])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let kavu = cards_13_bf(&s, P0, &STONE_KAVU);
    let power = ability_index(&s, kavu, "+1/+0");
    let tough = ability_index(&s, kavu, "+0/+1");
    let s = resolve_top(&activate(&s, P0, kavu, power, vec![], Payment::from_pool()).unwrap());
    assert_eq!(cards_13_pt(&s, kavu), (4, 3));
    let s = resolve_top(&activate(&s, P0, kavu, tough, vec![], Payment::from_pool()).unwrap());
    assert_eq!(cards_13_pt(&s, kavu), (4, 4));
}

#[test]
fn thornscape_familiar_discounts_red_and_white_spells_once() {
    let both = CardDefinition::creature(
        OracleId::new("test-rw"),
        "Test Red White",
        "{2}{R}{W}",
        &["Soldier"],
        1,
        1,
    );
    let s = Scenario::new()
        .battlefield(P0, &[THORNSCAPE_FAMILIAR])
        .card_in_hand(P0, both)
        .hand(P0, &[HILL_GIANT, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Green, 2)
        .build();
    // {2}{R}{W} costs {1}{R}{W}: one off, not two.
    let s2 = cast(
        &s,
        P0,
        &OracleId::new("test-rw"),
        vec![],
        Payment::from_pool(),
    );
    assert_eq!(s2.player(P0).mana_pool.total(), 1);
    // {3}{R} costs {2}{R}.
    let giant = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert_eq!(giant.player(P0).mana_pool.total(), 1);
    // A green spell costs the same.
    let bears = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
    assert_eq!(bears.player(P0).mana_pool.total(), 2);
}

#[test]
fn alpha_kavu_shrinks_power_and_grows_toughness_of_a_kavu() {
    let s = Scenario::new()
        .battlefield(P0, &[ALPHA_KAVU, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 2)
        .build();
    let kavu = colours_on(&s, P0, &ALPHA_KAVU);
    let bears = colours_on(&s, P0, &GRIZZLY_BEARS);
    let go = |t| {
        activate(
            &s,
            P0,
            kavu,
            ability_index(&s, kavu, "Kavu"),
            vec![Target::Object(t)],
            Payment::from_pool(),
        )
    };
    assert!(go(bears).is_err());
    let s = resolve_top(&go(kavu).unwrap());
    assert_eq!((s.power(kavu), s.toughness(kavu)), (Some(1), Some(3)));
}

/// Ruling: with no color to make, it can still be tapped, for nothing.
#[test]
fn quirion_explorer_can_be_tapped_for_nothing() {
    let s = Scenario::new().battlefield(P0, &[QUIRION_EXPLORER]).build();
    let explorer = cards_13_bf(&s, P0, &QUIRION_EXPLORER);
    let s = activate(&s, P0, explorer, 0, vec![], Payment::default()).unwrap();
    assert!(s.object(explorer).unwrap().tapped);
    assert_eq!(s.player(P0).mana_pool.total(), 0);
}

/// Rule 608.2b: an illegal first target's damage isn't prevented, the
/// second's still is.
#[test]
fn falling_timber_with_one_illegal_target() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[FOREST])
        .battlefield(P1, &[ARMORED_GUARDIAN, HILL_GIANT])
        .hand(P0, &[FALLING_TIMBER])
        .mana(P0, ManaType::Green, 3)
        .mana(P1, ManaType::Blue, 3)
        .build();
    let guardian = cards_13_bf(&s, P1, &ARMORED_GUARDIAN);
    let giant = cards_13_bf(&s, P1, &HILL_GIANT);
    let forest = cards_13_bf(&s, P0, &FOREST);
    let s = attack(&s, P1, &[guardian, giant], P0);
    let s = act(&s, GameAction::pass(P1));
    let kick = Payment {
        additional: vec![
            AdditionalCost::Kicker { times: 1 },
            AdditionalCost::Sacrifice(forest),
        ],
        ..Payment::from_pool()
    };
    let both = vec![Target::Object(guardian), Target::Object(giant)];
    let s = act(
        &cast(&s, P0, &FALLING_TIMBER, both, kick),
        GameAction::pass(P0),
    );
    let i = ability_index(&s, guardian, "shroud");
    let s = activate(&s, P1, guardian, i, vec![], Payment::from_pool()).unwrap();
    let s = advance_until(&s, |s| s.turn.step == Step::EndOfCombat);
    assert_eq!(s.player(P0).life, 18);
}
