//! Behaviour tests for the red cards of the Hobbit Eternal set
//! (HOC): each test casts, activates, triggers or attacks with the card and
//! checks the result against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// How many permanents with this subtype the player controls.
fn count_type(s: &GameState, p: PlayerId, subtype: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p)
        .filter(|o| s.characteristics(o.id).unwrap().has_subtype(subtype))
        .count()
}

/// Fíli and Kíli: "{T}: Add {R}{R}. Spend this mana only to cast Dwarf,
/// Equipment, and Saga spells."
#[test]
fn fili_and_kili_mana_casts_only_dwarves_equipment_and_sagas() {
    let s = Scenario::new()
        .battlefield(P0, &[FILI_AND_KILI_JOYOUS])
        .hand(
            P0,
            &[
                BONESPLITTER,
                DWARVEN_WARRIORS,
                SHOCK,
                SOL_RING,
                THE_FLAME_OF_KELD,
            ],
        )
        .build();
    let id = bf(&s, P0, &FILI_AND_KILI_JOYOUS);
    let i = s
        .characteristics(id)
        .unwrap()
        .abilities
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let s = activate(&s, P0, id, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 2);
    for card in [&SHOCK, &SOL_RING] {
        assert!(
            try_cast(&s, P0, card, vec![Target::Player(P1)], Payment::from_pool()).is_err()
                && try_cast(&s, P0, card, vec![], Payment::from_pool()).is_err(),
            "{card}"
        );
    }
    let equipped = cast(&s, P0, &BONESPLITTER, vec![], Payment::from_pool());
    assert_eq!(equipped.player(P0).mana_pool.total(), 1);
    cast(&s, P0, &THE_FLAME_OF_KELD, vec![], Payment::from_pool());
    // {2}{R}: two of it from this ability.
    let mut dwarf = s.clone();
    dwarf.players[0].mana_pool.add(ManaType::Red, 1);
    cast(&dwarf, P0, &DWARVEN_WARRIORS, vec![], Payment::from_pool());
}

/// Dragon's Desire: "Add {R} for each artifact your opponents control."
#[test]
fn dragons_desire_counts_only_the_opponents_artifacts() {
    let s = Scenario::new()
        .hand(P0, &[DRAGONS_DESIRE])
        .battlefield(P0, &[SOL_RING])
        .battlefield(P1, &[SOL_RING, ORNITHOPTER, BONESPLITTER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 4)
        .build();
    let s = resolve_top(&cast(&s, P0, &DRAGONS_DESIRE, vec![], Payment::from_pool()));
    assert_eq!(s.player(P0).mana_pool.total(), 3);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 3);
}

/// Thorin, Company's Leader: "Whenever a Dwarf you control deals combat
/// damage to a player or battle, create two Treasure tokens" — once for
/// each Dwarf (ruling); a creature that isn't one makes none.
#[test]
fn thorin_companys_leader_makes_two_treasures_for_each_dwarf() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[THORIN_COMPANYS_LEADER, DWARVEN_WARRIORS, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[DWARVEN_WARRIORS])
        .build();
    let s = at_declare_attackers(&s);
    let attackers = [
        bf(&s, P0, &THORIN_COMPANYS_LEADER),
        bf(&s, P0, &DWARVEN_WARRIORS),
        bf(&s, P0, &GRIZZLY_BEARS),
    ];
    let s = attack(&s, P0, &attackers, P1);
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(s.stack.len(), 2, "one trigger for each Dwarf");
    assert_eq!(count_type(&resolve_stack(&s), P0, "Treasure"), 4);
}

/// The same for combat damage to a battle.
#[test]
fn thorin_companys_leader_makes_treasures_for_damage_to_a_battle() {
    let s = Scenario::new()
        .battlefield(P0, &[THORIN_COMPANYS_LEADER])
        .battlefield(P0, &[INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER])
        .build();
    let s = at_declare_attackers(&s);
    let battle = bf(&s, P0, &INVASION_OF_DOMINARIA_SERRA_FAITHKEEPER);
    let s = act(
        &s,
        GameAction::declare_attackers(
            P0,
            vec![AttackDeclaration {
                attacker: bf(&s, P0, &THORIN_COMPANYS_LEADER),
                target: AttackTarget::Battle(battle),
            }],
        )
        .build(),
    );
    let s = advance_until(&s, |s| {
        s.turn.step == Step::CombatDamage && s.priority.is_some()
    });
    assert_eq!(count_type(&resolve_stack(&s), P0, "Treasure"), 2);
}

/// "{10}: Creatures you control gain double strike until end of turn."
#[test]
fn thorin_companys_leader_gives_your_creatures_double_strike() {
    let s = Scenario::new()
        .battlefield(P0, &[THORIN_COMPANYS_LEADER, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 10)
        .unknown_library(P1, 3)
        .build();
    let s = resolve_top(
        &use_ability(&s, P0, &THORIN_COMPANYS_LEADER, "double strike", vec![]).unwrap(),
    );
    let mine = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(s.has_keyword(mine, Keyword::DoubleStrike));
    assert!(s.has_keyword(bf(&s, P0, &THORIN_COMPANYS_LEADER), Keyword::DoubleStrike));
    assert!(!s.has_keyword(bf(&s, P1, &GRIZZLY_BEARS), Keyword::DoubleStrike));
    let s = advance_until(&s, |s| s.turn.active_player == P1 && s.priority.is_some());
    assert!(!s.has_keyword(mine, Keyword::DoubleStrike));
}
