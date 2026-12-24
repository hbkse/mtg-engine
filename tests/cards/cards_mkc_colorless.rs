//! Behaviour tests for the colorless Murders at Karlov Manor Commander (MKC)
//! cards: each test plays the card and checks the result against its oracle
//! text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// The disguise payment (casting face down, or turning face up).
fn disguise() -> Payment {
    Payment {
        alternative: Some(AlternativeCost::Disguise),
        ..Payment::from_pool()
    }
}

fn plus_counters(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

/// Resolves everything on the stack.
fn play_out(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() {
        s = resolve_top(&s);
    }
    s
}

/// Panoptic Projektor: "{T}: The next face-down creature spell you cast this
/// turn costs {3} less to cast." A face-up creature spell neither costs less
/// nor uses it up, and only one spell costs less.
#[test]
fn panoptic_projektor_makes_the_next_face_down_spell_cost_three_less() {
    let s = Scenario::new()
        .battlefield(P0, &[PANOPTIC_PROJEKTOR])
        .hand(
            P0,
            &[CROWD_CONTROL_WARDEN, EXPERIMENT_TWELVE, GRIZZLY_BEARS],
        )
        .mana(P0, ManaType::Green, 2)
        .build();
    let face_down = |s: &GameState, card: &OracleId| {
        let id = s.find_in_hand(P0, card).unwrap();
        cast_from(s, P0, id, vec![], disguise())
    };
    assert!(
        face_down(&s, &EXPERIMENT_TWELVE).is_err(),
        "two mana of three"
    );
    let s = resolve_top(&use_ability(&s, P0, &PANOPTIC_PROJEKTOR, "face-down", vec![]).unwrap());
    let bears = play(&s, P0, &GRIZZLY_BEARS, vec![]);
    assert!(
        bears.player(P0).mana_pool.is_empty(),
        "Grizzly Bears cost {{1}}{{G}}"
    );
    let s = resolve_top(&face_down(&bears, &EXPERIMENT_TWELVE).unwrap());
    let id = *s.permanents_controlled_by(P0).last().unwrap();
    assert!(s.object(id).unwrap().face_down);
    assert!(
        face_down(&s, &CROWD_CONTROL_WARDEN).is_err(),
        "only the next one"
    );
}

/// Panoptic Projektor: "If turning a face-down permanent face up causes a
/// triggered ability of a permanent you control to trigger, that ability
/// triggers an additional time." The permanent's own ability too; with two
/// Projektors, three times.
#[test]
fn panoptic_projektor_doubles_turned_face_up_triggers() {
    for (projektors, times) in [(1, 2), (2, 3)] {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &vec![PANOPTIC_PROJEKTOR; projektors])
            .hand(P0, &[EXPERIMENT_TWELVE])
            .build();
        let card = s.find_in_hand(P0, &EXPERIMENT_TWELVE).unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], disguise()).unwrap());
        let id = *s.permanents_controlled_by(P0).last().unwrap();
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id).payment(disguise()).build(),
        );
        assert_eq!(s.stack.len(), times);
        // Its power as each resolves: 4, then 8, then 16.
        assert_eq!(pt(&play_out(&s), id).0, 4 << times);
    }
}

/// Panoptic Projektor: an ability of an opponent's permanent isn't doubled,
/// though the permanent turned up may be anyone's; nor is a replacement
/// effect ("as this creature is turned face up").
#[test]
fn panoptic_projektor_leaves_opponents_triggers_and_replacements_alone() {
    let run = |projektor: PlayerId| {
        let s = plenty(Scenario::new(), P0)
            .battlefield(P0, &[GRIZZLY_BEARS, SECRET_PLANS])
            .battlefield(projektor, &[PANOPTIC_PROJEKTOR])
            .hand(P0, &[CROWD_CONTROL_WARDEN])
            .unknown_library(P0, 5)
            .build();
        let card = s.find_in_hand(P0, &CROWD_CONTROL_WARDEN).unwrap();
        let s = resolve_top(&cast_from(&s, P0, card, vec![], disguise()).unwrap());
        let id = *s.permanents_controlled_by(P0).last().unwrap();
        let s = act(
            &s,
            GameAction::turn_face_up(P0, id).payment(disguise()).build(),
        );
        (s, id)
    };
    let (theirs, _) = run(P1);
    assert_eq!(theirs.stack.len(), 1, "Secret Plans is P0's");
    let (mine, warden) = run(P0);
    assert_eq!(mine.stack.len(), 2);
    assert_eq!(plus_counters(&mine, warden), 1, "one other creature, once");
}

/// P0 has cast Ransom Note, with these cards on top of the library, and is
/// surveilling; two Forests are left for its ability.
fn ransom_note(library: &[OracleId]) -> GameState {
    let s = Scenario::new()
        .turn(3)
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[RANSOM_NOTE])
        .mana(P0, ManaType::Colorless, 1)
        .library(P0, library)
        .unknown_library(P1, 5)
        .build();
    let s = play(&s, P0, &RANSOM_NOTE, vec![]);
    if s.pending.is_none() {
        resolve_top(&s)
    } else {
        s
    }
}

/// "{2}, Sacrifice this artifact: Choose one —", in that mode.
fn use_note(s: &GameState, mode: usize, targets: Vec<Target>) -> Result<GameState, InvalidAction> {
    let note = bf(s, P0, &RANSOM_NOTE);
    let i = ability_index(s, note, "Choose one");
    let action = GameAction::activate(P0, note, i)
        .mode(mode)
        .targets(targets)
        .payment(Payment::tap(&s.find_all_on_battlefield(P0, &FOREST)))
        .build();
    apply(s, action, &ApplyFlags::NONE)
}

/// Ransom Note: "When this artifact enters, surveil 1." "Choose one — Cloak
/// the top card of your library. Goad target creature. Draw a card." It's a
/// Clue.
#[test]
fn ransom_note_surveils_then_does_one_of_three_things() {
    let s = ransom_note(&[BEAR_CUB, HILL_GIANT, SHOCK]);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::Surveil { .. },
            ..
        })
    ));
    let cub = find_in_library(&s, P0, &BEAR_CUB).unwrap();
    let s = choose(&s, P0, vec![cub]);
    assert!(s.find_in_graveyard(P0, &BEAR_CUB).is_some());
    let note = bf(&s, P0, &RANSOM_NOTE);
    assert!(s.characteristics(note).unwrap().has_subtype("Clue"));

    // The top card, face down, a 2/2 with ward {2}.
    let cloaked = use_note(&s, 0, vec![]).unwrap();
    assert!(cloaked.find_in_graveyard(P0, &RANSOM_NOTE).is_some());
    let cloaked = resolve_top(&cloaked);
    let down = cloaked
        .permanents()
        .find(|o| o.face_down && o.controller == P0)
        .unwrap()
        .id;
    assert_eq!(pt(&cloaked, down), (2, 2));
    assert_eq!(cloaked.abilities_of(down), vec![Ability::ward("{2}", 0)]);
    assert!(find_in_library(&cloaked, P0, &HILL_GIANT).is_none());

    let bears = bf(&s, P1, &GRIZZLY_BEARS);
    assert!(use_note(&s, 1, vec![]).is_err(), "it has a target");
    let goaded = resolve_top(&use_note(&s, 1, vec![Target::Object(bears)]).unwrap());
    assert_eq!(goaded.goaders(bears), vec![P0]);
    assert_eq!(goaded.player(P0).hand.len(), 0);

    let drawn = resolve_top(&use_note(&s, 2, vec![]).unwrap());
    assert!(drawn.find_in_hand(P0, &HILL_GIANT).is_some());
    assert!(drawn.goaders(bears).is_empty());
}
