//! Behaviour tests for the Nemesis (NEM) lands.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn neml_on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

#[test]
fn nem_kor_haven_prevents_the_attackers_combat_damage() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[HILL_GIANT])
        .battlefield(P1, &[KOR_HAVEN])
        .mana(P1, ManaType::White, 1)
        .mana(P1, ManaType::Colorless, 1)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let giant = neml_on(&s, P0, &HILL_GIANT);
    let haven = neml_on(&s, P1, &KOR_HAVEN);
    let i = ability_index(&s, haven, "Prevent all combat damage");
    assert!(
        activate(
            &s,
            P0,
            haven,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = act(&attack(&s, P0, &[giant], P1), GameAction::pass(P0));
    let s = resolve_stack(
        &activate(
            &s,
            P1,
            haven,
            i,
            vec![Target::Object(giant)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = advance_until(&s, |s| s.turn.step == Step::PostcombatMain);
    assert_eq!(s.players[1].life, 20);
}

/// Kor Haven prevents combat damage only: the attacker's ability still
/// deals damage.
#[test]
fn nem_kor_haven_leaves_noncombat_damage_alone() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[LACCOLITH_WARRIOR])
        .battlefield(P1, &[KOR_HAVEN, GRIZZLY_BEARS, HILL_GIANT])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let warrior = neml_on(&s, P0, &LACCOLITH_WARRIOR);
    let haven = neml_on(&s, P1, &KOR_HAVEN);
    let bears = neml_on(&s, P1, &GRIZZLY_BEARS);
    let giant = neml_on(&s, P1, &HILL_GIANT);
    let mut s = act(&attack(&s, P0, &[warrior], P1), GameAction::pass(P0));
    s.player_mut(P1).mana_pool.add(ManaType::White, 2);
    let i = ability_index(&s, haven, "Prevent all combat damage");
    let s = resolve_stack(
        &activate(
            &s,
            P1,
            haven,
            i,
            vec![Target::Object(warrior)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = to_declare_blockers(&s);
    let s = try_declare_blocks(&s, P1, &[(bears, warrior)]).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(giant)]);
    let s = option(&resolve_top(&s), P0, 1);
    assert!(
        act(&s, GameAction::pass(P0))
            .find_on_battlefield(P1, &HILL_GIANT)
            .is_none()
    );
}

#[test]
fn nem_raths_edge_pings_by_sacrificing_a_land() {
    let s = Scenario::new()
        .battlefield(P0, &[RATHS_EDGE, FOREST])
        .mana(P0, ManaType::Colorless, 4)
        .build();
    let edge = neml_on(&s, P0, &RATHS_EDGE);
    let forest = neml_on(&s, P0, &FOREST);
    let i = ability_index(&s, edge, "deals 1 damage");
    let payment = |land| Payment {
        additional: vec![AdditionalCost::Sacrifice(land)],
        ..Payment::from_pool()
    };
    for land in [forest, edge] {
        let s2 = resolve_stack(
            &activate(&s, P0, edge, i, vec![Target::Player(P1)], payment(land)).unwrap(),
        );
        assert_eq!(s2.players[1].life, 19);
    }
}

#[test]
fn nem_terrain_generator_puts_a_basic_land_tapped_without_using_the_land_drop() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRAIN_GENERATOR])
        .hand(P0, &[FOREST, PLAINS, KOR_HAVEN])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let generator = neml_on(&s, P0, &TERRAIN_GENERATOR);
    let i = ability_index(&s, generator, "basic land card");
    let s = resolve_stack(&activate(&s, P0, generator, i, vec![], Payment::from_pool()).unwrap());
    let haven = s.find_in_hand(P0, &KOR_HAVEN).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![haven]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    // Optional: choosing nothing is fine.
    let none = choose(&s, P0, vec![]);
    assert!(none.find_on_battlefield(P0, &FOREST).is_none());
    let forest = s.find_in_hand(P0, &FOREST).unwrap();
    let s = choose(&s, P0, vec![forest]);
    assert!(s.object(neml_on(&s, P0, &FOREST)).unwrap().tapped);
    let s = play_land(&s, P0, &PLAINS);
    assert!(s.find_on_battlefield(P0, &PLAINS).is_some());
}
