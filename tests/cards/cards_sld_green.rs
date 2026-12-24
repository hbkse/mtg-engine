//! Behaviour tests for the green cards of Secret Lair Drop (SLD): each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

const CASAL: OracleId = CASAL_LURKWOOD_PATHFINDER_CASAL_PATHBREAKER_OWLBEAR;

/// A Forest card, basic or not, tapped.
#[test]
fn casal_lurkwood_pathfinder_finds_a_forest() {
    let s = Scenario::new()
        .hand(P0, &[CASAL])
        .library(P0, &[ISLAND, DRYAD_ARBOR, GRIZZLY_BEARS])
        .mana(P0, ManaType::Green, 4)
        .build();
    let s = resolve_top(&play(&s, P0, &CASAL, vec![]));
    let arbor = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id.as_ref() == Some(&DRYAD_ARBOR));
    let s = choose(&s, P0, vec![arbor.unwrap()]);
    assert!(s.object(bf(&s, P0, &DRYAD_ARBOR)).unwrap().tapped);
}

/// {1}{G} transforms her; other legendary creatures get +2/+2 and trample.
/// Declining leaves her as she is.
#[test]
fn casal_lurkwood_pathfinder_transforms_as_she_attacks() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[CASAL, ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS, FOREST, FOREST],
        )
        .step(Step::DeclareAttackers)
        .build();
    let casal = bf(&s, P0, &CASAL);
    let s = resolve_top(&attack(&s, P0, &[casal], P1));
    let declined = pay(&s, P0, None);
    assert_eq!(pt(&declined, casal), (3, 3));
    let forests = s.find_all_on_battlefield(P0, &FOREST);
    let s = pay(&s, P0, Some(Payment::tap(&forests)));
    assert_eq!(face_name(&s, casal), "Casal, Pathbreaker Owlbear");
    assert_eq!(s.characteristics(casal).unwrap().colors, vec![Color::Green]);
    let s = resolve_top(&s);
    assert_eq!(pt(&s, casal), (6, 6));
    let isamaru = bf(&s, P0, &ISAMARU_HOUND_OF_KONDA);
    assert_eq!(pt(&s, isamaru), (4, 4));
    assert!(s.has_keyword(isamaru, Keyword::Trample));
    assert_eq!(pt(&s, bf(&s, P0, &GRIZZLY_BEARS)), (2, 2));
}

/// The Owlbear turns back at your upkeep, not your opponent's.
#[test]
fn casal_pathbreaker_owlbear_transforms_at_your_upkeep() {
    let s = at_upkeep_of(Scenario::new().battlefield_transformed(P0, &[CASAL]), P1);
    assert!(s.stack.is_empty());
    let s = at_upkeep_of(Scenario::new().battlefield_transformed(P0, &[CASAL]), P0);
    let s = resolve_top(&s);
    assert_eq!(
        face_name(&s, bf(&s, P0, &CASAL)),
        "Casal, Lurkwood Pathfinder"
    );
}

/// Shai-Hulud: a land for each player who controlled a permanent it
/// destroyed, a basic or a Desert, tapped.
#[test]
fn shai_hulud_fetches_a_land_for_each_player_who_lost_something() {
    let s = Scenario::new()
        .hand(P0, &[SHAI_HULUD])
        .battlefield(P0, &[SOL_RING, ORNITHOPTER])
        .battlefield(P1, &[GLORIOUS_ANTHEM, DARKSTEEL_RELIC])
        .library(P0, &[FOREST, SUNSCORCHED_DESERT, KARAKAS])
        .mana(P0, ManaType::Green, 9)
        .build();
    let s = resolve_stack(&cast(&s, P0, &SHAI_HULUD, vec![], Payment::from_pool()));
    assert!(s.find_on_battlefield(P1, &GLORIOUS_ANTHEM).is_none());
    assert!(s.find_on_battlefield(P1, &DARKSTEEL_RELIC).is_some());
    let [forest, desert, karakas] =
        [&FOREST, &SUNSCORCHED_DESERT, &KARAKAS].map(|c| find_in_library(&s, P0, c).unwrap());
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![forest, karakas]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![forest, desert]);
    for land in [&FOREST, &SUNSCORCHED_DESERT] {
        assert!(s.object(bf(&s, P0, land)).unwrap().tapped);
    }
}

/// Shai-Hulud: one player's permanents fetch one land, however many; none
/// destroyed (indestructible) fetches none.
#[test]
fn shai_hulud_counts_players_not_permanents() {
    let entering = |theirs: &[OracleId]| {
        let s = Scenario::new()
            .hand(P0, &[SHAI_HULUD])
            .battlefield(P1, theirs)
            .library(P0, &[FOREST, FOREST, SWAMP])
            .mana(P0, ManaType::Green, 9)
            .build();
        resolve_stack(&cast(&s, P0, &SHAI_HULUD, vec![], Payment::from_pool()))
    };
    let s = entering(&[SOL_RING, MIND_STONE]);
    let forests: Vec<ObjectId> = s.player(P0).library[..].to_vec();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: forests[..2].to_vec()
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, forests[..1].to_vec());
    assert_eq!(s.player(P0).library.len(), 2);
    let none = entering(&[DARKSTEEL_RELIC]);
    assert!(none.pending.is_none() && none.stack.is_empty());
    assert_eq!(none.player(P0).library.len(), 3);
}
