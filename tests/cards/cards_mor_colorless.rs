//! Morningtide (MOR) colorless cards: the Kindred Equipment.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Answers whatever is pending or on the stack: a yes/no with `yes` (1 is
/// yes), a choice of cards with `picks`.
fn drive_eq(s: &GameState, yes: usize, picks: Vec<ObjectId>) -> GameState {
    let mut s = s.clone();
    for _ in 0..40 {
        if s.pending.is_some() {
            s = match apply(
                &s,
                GameAction::ChooseOption {
                    player: P0,
                    option: yes,
                },
                &ApplyFlags::NONE,
            ) {
                Ok(next) => next,
                Err(_) => choose(&s, P0, picks.clone()),
            };
        } else if !s.stack.is_empty() {
            s = resolve_top(&s);
        } else {
            break;
        }
    }
    s
}

fn pt(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

/// Each Kindred Equipment: "Whenever a [type] creature enters, you may attach
/// this Equipment to it" (any controller's creature), and only that type.
#[test]
fn kindred_equipment_attaches_to_a_creature_of_its_type_entering() {
    let table: [(OracleId, OracleId, ManaType, u32); 5] = [
        (CLOAK_AND_DAGGER, NOGGLE_BANDIT, ManaType::Blue, 3),
        (OBSIDIAN_BATTLE_AXE, WINNOWER_PATROL, ManaType::Green, 3),
        (DIVINERS_WAND, STONYBROOK_SCHOOLMASTER, ManaType::White, 3),
        (THORNBITE_STAFF, WOLF_SKULL_SHAMAN, ManaType::Green, 2),
        (VETERANS_ARMAMENTS, KITHKIN_ZEPHYRNAUT, ManaType::White, 3),
    ];
    for (equipment, creature, mana, n) in table {
        for yes in [1, 0] {
            let s = Scenario::new()
                .battlefield(P0, std::slice::from_ref(&equipment))
                .hand(P0, &[creature.clone(), GRIZZLY_BEARS])
                .mana(P0, mana, n)
                .mana(P0, ManaType::Green, 2)
                .build();
            let e = s.find_on_battlefield(P0, &equipment).unwrap();
            let s = cast(&s, P0, &creature, vec![], Payment::from_pool());
            let s = drive_eq(&s, yes, vec![]);
            let c = s.find_on_battlefield(P0, &creature).unwrap();
            assert_eq!(
                s.object(e).unwrap().attached_to,
                (yes == 1).then_some(c),
                "{equipment}"
            );
        }
        // A creature of another type doesn't trigger it.
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&equipment))
            .hand(P0, &[GRIZZLY_BEARS])
            .mana(P0, ManaType::Green, 2)
            .build();
        let s = cast(&s, P0, &GRIZZLY_BEARS, vec![], Payment::from_pool());
        assert_eq!(s.stack.len(), 1, "{equipment}: a Bear isn't its type");
    }
}

#[test]
fn kindred_equipment_attaches_to_an_opponents_creature_too() {
    let s = Scenario::new()
        .active_player(P1)
        .battlefield(P0, &[OBSIDIAN_BATTLE_AXE])
        .hand(P1, &[WINNOWER_PATROL])
        .mana(P1, ManaType::Green, 3)
        .build();
    let e = s.find_on_battlefield(P0, &OBSIDIAN_BATTLE_AXE).unwrap();
    let s = cast(&s, P1, &WINNOWER_PATROL, vec![], Payment::from_pool());
    // The Equipment's controller (P0) decides.
    let s = drive_eq(&s, 1, vec![]);
    let c = s.find_on_battlefield(P1, &WINNOWER_PATROL).unwrap();
    assert_eq!(s.object(e).unwrap().attached_to, Some(c));
    assert_eq!(s.object(e).unwrap().controller, P0);
}

/// Cloak and Dagger: equipped creature gets +2/+0 and has shroud; Equip {3}.
#[test]
fn cloak_and_dagger_gives_power_and_shroud() {
    let s = Scenario::new()
        .battlefield(P0, &[CLOAK_AND_DAGGER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let e = s.find_on_battlefield(P0, &CLOAK_AND_DAGGER).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(4), Some(2)));
    assert!(s.has_keyword(bears, Keyword::Shroud));
}

/// Obsidian Battle-Axe: +2/+1 and haste.
#[test]
fn obsidian_battle_axe_gives_power_toughness_and_haste() {
    let s = Scenario::new()
        .battlefield(P0, &[OBSIDIAN_BATTLE_AXE, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let e = s.find_on_battlefield(P0, &OBSIDIAN_BATTLE_AXE).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert_eq!(pt(&s, bears), (Some(4), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Haste));
}

/// Diviner's Wand: the equipped creature has "{4}: Draw a card" and gets +1/+1
/// and flying whenever you draw.
#[test]
fn diviners_wand_grants_a_draw_ability_and_a_draw_trigger() {
    let s = Scenario::new()
        .battlefield(P0, &[DIVINERS_WAND, GRIZZLY_BEARS])
        .unknown_library(P0, 4)
        .mana(P0, ManaType::Colorless, 3)
        .mana(P0, ManaType::Green, 4)
        .build();
    let e = s.find_on_battlefield(P0, &DIVINERS_WAND).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, e, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::with_pool(Payment::from_pool(), vec![0, 1, 2]),
        )
        .unwrap(),
    );
    let j = ability_index(&s, bears, "Draw a card");
    let s = resolve_top(&activate(&s, P0, bears, j, vec![], Payment::from_pool()).unwrap());
    let s = drive_eq(&s, 1, vec![]);
    assert_eq!(s.player(P0).hand.len(), 1);
    assert_eq!(pt(&s, bears), (Some(3), Some(3)));
    assert!(s.has_keyword(bears, Keyword::Flying));
}

/// Thornbite Staff: the equipped creature has "{2}, {T}: 1 damage to any
/// target" and untaps whenever a creature dies.
#[test]
fn thornbite_staff_pings_and_untaps_when_a_creature_dies() {
    let s = Scenario::new()
        .hand(P0, &[SHOCK])
        .battlefield(P0, &[THORNBITE_STAFF, GRIZZLY_BEARS])
        .battlefield(P1, &[ELITE_VANGUARD])
        .mana(P0, ManaType::Colorless, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let e = s.find_on_battlefield(P0, &THORNBITE_STAFF).unwrap();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let ev = s.find_on_battlefield(P1, &ELITE_VANGUARD).unwrap();
    let i = ability_index(&s, e, "Equip");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            e,
            i,
            vec![Target::Object(bears)],
            Payment::with_pool(Payment::from_pool(), vec![0, 1, 2, 3]),
        )
        .unwrap(),
    );
    let j = ability_index(&s, bears, "deals 1 damage to any target");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            bears,
            j,
            vec![Target::Player(P1)],
            Payment::with_pool(Payment::from_pool(), vec![0, 1]),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 19);
    assert!(s.object(bears).unwrap().tapped);
    // A creature dying untaps it.
    let s = cast(
        &s,
        P0,
        &SHOCK,
        vec![Target::Object(ev)],
        Payment::from_pool(),
    );
    let s = drive_eq(&s, 1, vec![]);
    assert!(s.find_in_graveyard(P1, &ELITE_VANGUARD).is_some());
    assert!(!s.object(bears).unwrap().tapped);
}

/// Veteran's Armaments: whenever the equipped creature attacks or blocks it
/// gets +1/+1 for each attacking creature.
#[test]
fn veterans_armaments_pumps_for_each_attacking_creature() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS, HILL_GIANT])
        .attached(P0, &VETERANS_ARMAMENTS, P0, &GRIZZLY_BEARS)
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    let s = attack(&s, P0, &[bears, giant], P1);
    let s = drive_eq(&s, 1, vec![]);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)), "two attackers: +2/+2");
}

#[test]
fn veterans_armaments_pumps_when_blocking_too() {
    let s = Scenario::new()
        .active_player(P1)
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &VETERANS_ARMAMENTS, P0, &GRIZZLY_BEARS)
        .battlefield(P1, &[HILL_GIANT, AIR_ELEMENTAL])
        .build();
    let bears = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
    let air = s.find_on_battlefield(P1, &AIR_ELEMENTAL).unwrap();
    let s = attack(&s, P1, &[giant, air], P0);
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::DeclareBlockers { .. }))
    });
    let s = block(&s, P0, bears, giant);
    let s = drive_eq(&s, 1, vec![]);
    assert_eq!(pt(&s, bears), (Some(4), Some(4)));
}
