//! Behaviour tests for the black Darksteel (DST) cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn on(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card).unwrap()
}

fn has(s: &GameState, p: PlayerId, card: &OracleId) -> bool {
    s.find_on_battlefield(p, card).is_some()
}

fn go(s: &GameState, p: PlayerId, card: &OracleId, targets: Vec<Target>) -> GameState {
    cast(s, p, card, targets, Payment::from_pool())
}

/// Mephitic Ooze destroys the creature it damaged, regeneration or not.
#[test]
fn mephitic_ooze_dissolves_what_it_damages() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[MEPHITIC_OOZE, ORNITHOPTER])
        .battlefield(P1, &[SERRA_ANGEL])
        .build();
    let ooze = on(&s, P0, &MEPHITIC_OOZE);
    let s = to_declare_blockers(&attack(&s, P0, &[ooze], P1));
    let s = block(&s, P1, on(&s, P1, &SERRA_ANGEL), ooze);
    let s = resolve_top(&advance_until(&s, |s| !s.stack.is_empty()));
    assert!(!has(&s, P1, &SERRA_ANGEL) && has(&s, P0, &MEPHITIC_OOZE));
}

/// Murderous Spoils: the Equipment the creature wore becomes yours.
#[test]
fn murderous_spoils_loots_the_body() {
    let s = Scenario::new()
        .battlefield(P1, &[HILL_GIANT, VULSHOK_MORNINGSTAR])
        .attached(P1, &SKULLCLAMP, P1, &HILL_GIANT)
        .hand(P0, &[MURDEROUS_SPOILS])
        .mana(P0, ManaType::Black, 6)
        .build();
    let giant = Target::Object(on(&s, P1, &HILL_GIANT));
    let s = resolve_top(&go(&s, P0, &MURDEROUS_SPOILS, vec![giant]));
    assert!(has(&s, P0, &SKULLCLAMP) && has(&s, P1, &VULSHOK_MORNINGSTAR));
}

/// Death Cloud: life, then discards, then creatures, then lands.
#[test]
fn death_cloud_takes_x_of_everything() {
    let s = Scenario::new()
        .battlefield(P0, &[FOREST, SWAMP, SWAMP])
        .battlefield(P1, &[HILL_GIANT, FOREST])
        .hand(P0, &[DEATH_CLOUD, FOREST])
        .unknown_hand(P1, 1)
        .mana(P0, ManaType::Black, 4)
        .build();
    let swamp = on(&s, P0, &SWAMP);
    let s = resolve_top(&cast_x(
        &s,
        P0,
        &DEATH_CLOUD,
        vec![],
        1,
        Payment::from_pool(),
    ));
    let s = choose(&s, P0, vec![swamp]);
    assert_eq!((s.player(P0).life, s.player(P1).life), (19, 19));
    assert!(s.player(P0).hand.is_empty() && s.player(P1).hand.is_empty());
    assert_eq!(s.battlefield.len(), 2);
}

/// Scrounge: the opponent chooses, and the artifact is yours.
#[test]
fn scrounge_is_the_opponents_choice() {
    let s = Scenario::new()
        .graveyard(P1, &[ORNITHOPTER, CHROME_MOX, FOREST])
        .hand(P0, &[SCROUNGE])
        .mana(P0, ManaType::Black, 3)
        .build();
    let thopter = s.find_in_graveyard(P1, &ORNITHOPTER).unwrap();
    let s = resolve_top(&go(&s, P0, &SCROUNGE, vec![Target::Player(P1)]));
    let s = choose(&s, P1, vec![thopter]);
    assert!(has(&s, P0, &ORNITHOPTER));
}

/// Screams from Within comes back from the graveyard as its creature dies.
#[test]
fn screams_from_within_goes_on_to_the_next() {
    let s = Scenario::new()
        .battlefield(P1, &[SAVANNAH_LIONS, HILL_GIANT])
        .hand(P0, &[SCREAMS_FROM_WITHIN])
        .mana(P0, ManaType::Black, 3)
        .build();
    let lions = Target::Object(on(&s, P1, &SAVANNAH_LIONS));
    let s = resolve_top(&go(&s, P0, &SCREAMS_FROM_WITHIN, vec![lions]));
    assert!(!has(&s, P1, &SAVANNAH_LIONS));
    let s = resolve_top(&s);
    let giant = on(&s, P1, &HILL_GIANT);
    let s = if s.pending.is_some() {
        choose(&s, P0, vec![giant])
    } else {
        s
    };
    assert_eq!(s.power(giant), Some(2));
}

/// Pulse of the Dross: the player shows three cards, you pick the one
/// discarded, and it comes back while they still hold more.
#[test]
fn pulse_of_the_dross_takes_one_of_three() {
    let s = Scenario::new()
        .hand(P0, &[PULSE_OF_THE_DROSS])
        .hand(P1, &[FOREST, ISLAND, SWAMP, HILL_GIANT])
        .mana(P0, ManaType::Black, 3)
        .build();
    let hand = s.player(P1).hand.clone();
    let s = resolve_top(&go(&s, P0, &PULSE_OF_THE_DROSS, vec![Target::Player(P1)]));
    let s = choose(&s, P1, hand[..3].to_vec());
    let kept = GameAction::ChooseObjects {
        player: P0,
        objects: vec![hand[3]],
    };
    assert!(apply(&s, kept, &ApplyFlags::NONE).is_err());
    let s = choose(&s, P0, vec![hand[1]]);
    assert!(s.find_in_graveyard(P1, &ISLAND).is_some());
    assert_eq!(s.player(P1).hand.len(), 3);
    assert!(s.find_in_hand(P0, &PULSE_OF_THE_DROSS).is_some());
}

/// "Target [permanent] and all others with the same name": a face-down
/// target has no name and so no namesakes (rule 201.2a), but is dealt with
/// itself. Echoing Decay and the other cards that say it.
#[test]
fn a_nameless_target_of_echoing_decay_and_its_kin() {
    let hide = CardDefinition::instant(OracleId::new("test-hide"), "Hide It", "{0}").spell(
        vec![TargetSpec::creature()],
        Effect::TurnFaceDown(Objects::Target(0)),
    );
    let setup = |card: &OracleId| {
        let s = plenty(
            Scenario::new()
                .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
                .hand(P0, std::slice::from_ref(card))
                .card_in_hand(P0, hide.clone()),
            P0,
        )
        .build();
        let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
        let hide = s.find_in_hand_named(P0, "Hide It").unwrap();
        let on = vec![Target::Object(bears)];
        let s = cast_from(&s, P0, hide, on, Payment::from_pool()).unwrap();
        (resolve_top(&s), bears)
    };
    let gone = |s: &GameState, card: &OracleId| {
        assert!(
            s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none(),
            "{card:?}"
        );
        assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    };
    for card in [
        ECHOING_DECAY,
        BILE_BLIGHT,
        MAELSTROM_PULSE,
        HOMING_LIGHTNING,
        LEGIONS_END,
        LEGIONS_TO_ASHES,
        DECLARATION_IN_STONE,
        SEVER_THE_BLOODLINE,
    ] {
        let (s, bears) = setup(&card);
        gone(&play(&s, P0, &card, vec![Target::Object(bears)]), &card);
    }
    for card in [DEPUTY_OF_DETENTION, DETENTION_SPHERE] {
        let (s, bears) = setup(&card);
        let s = play(&s, P0, &card, vec![]);
        let mut s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
        if s.pending.is_some() {
            s = option(&s, P0, 1);
        }
        gone(&s, &card);
    }
    let (s, bears) = setup(&IZZET_STATICASTER);
    let s = play(&s, P0, &IZZET_STATICASTER, vec![]);
    let on = vec![Target::Object(bears)];
    let s = resolve_top(&use_ability(&s, P0, &IZZET_STATICASTER, "{T}", on).unwrap());
    assert_eq!(s.object(bears).unwrap().damage, 1);
}
