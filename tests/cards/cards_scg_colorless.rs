//! Scourge (SCG): colorless cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Proteus Machine: a creature type for good, in place of Shapeshifter.
#[test]
fn proteus_machine_picks_a_type() {
    let s = Scenario::new()
        .hand(P0, &[PROTEUS_MACHINE])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 2)
        .build();
    let (s, machine) = play_face_down(&s, P0, &PROTEUS_MACHINE);
    let s = name(&resolve_top(&turn_face_up(&s, P0, machine, 0)), P0, "Elf");
    let s = advance_until(&s, |s| s.turn.number == 2);
    assert_eq!(s.characteristics(machine).unwrap().subtypes, ["Elf"]);
}

/// Stabilizer: nobody cycles.
#[test]
fn stabilizer_stops_cycling() {
    let s = Scenario::new()
        .battlefield(P1, &[STABILIZER])
        .hand(P0, &[SPARK_SPRAY])
        .unknown_library(P0, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let spray = s.find_in_hand(P0, &SPARK_SPRAY).unwrap();
    let i = ability_index(&s, spray, "Cycling");
    assert!(activate(&s, P0, spray, i, vec![], Payment::from_pool()).is_err());
}

/// Temple of the False God needs five lands, itself included.
#[test]
fn temple_of_the_false_god_needs_five_lands() {
    for (others, works) in [(3, false), (4, true)] {
        let s = Scenario::new()
            .battlefield(P0, &[TEMPLE_OF_THE_FALSE_GOD])
            .battlefield(P0, &vec![FOREST; others])
            .build();
        let temple = bf(&s, P0, &TEMPLE_OF_THE_FALSE_GOD);
        let mana = activate(&s, P0, temple, 0, vec![], Payment::default());
        assert_eq!(mana.is_ok(), works);
    }
}
