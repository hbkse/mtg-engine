//! Behaviour tests for the green cards of the Jurassic World Collection
//! (REX): each test casts, activates, triggers or attacks with the card and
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

/// Resolves the stack until it's empty or something is asked.
fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Life Finds a Way: "Whenever a nontoken creature you control with power 4
/// or greater enters, populate." Not for a weaker creature, nor for the
/// token it makes, whatever its power.
#[test]
fn life_finds_a_way_populates_for_a_big_nontoken_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[LIFE_FINDS_A_WAY])
        .hand(P0, &[RAISE_THE_ALARM, HILL_GIANT, CRAW_WURM])
        .mana(P0, ManaType::White, 2)
        .mana(P0, ManaType::Red, 4)
        .mana(P0, ManaType::Green, 10)
        .build();
    // No creature token: nothing.
    let none = settle(&cast(&s, P0, &CRAW_WURM, vec![], Payment::from_pool()));
    assert_eq!(none.permanents().filter(|o| o.controller == P0).count(), 2);
    let mut s = settle(&cast(
        &s,
        P0,
        &RAISE_THE_ALARM,
        vec![],
        Payment::from_pool(),
    ));
    s.players[0].mana_pool.add(ManaType::Red, 4);
    s.players[0].mana_pool.add(ManaType::Green, 6);
    let s = settle(&cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()));
    assert_eq!(count_type(&s, P0, "Soldier"), 2, "power 3");
    let mut s = s;
    s.players[0].mana_pool.add(ManaType::Green, 6);
    let s = settle(&cast(&s, P0, &CRAW_WURM, vec![], Payment::from_pool()));
    let s = if s.pending.is_some() {
        let soldier = s
            .permanents()
            .find(|o| o.card.subtypes.contains(&"Soldier".to_string()))
            .unwrap()
            .id;
        settle(&choose(&s, P0, vec![soldier]))
    } else {
        s
    };
    assert_eq!(count_type(&s, P0, "Soldier"), 3);
}

/// Savage Order: the sacrifice needs power 4 or greater; the Dinosaur is
/// indestructible through the opponent's turn, until yours.
#[test]
fn savage_order_fetches_an_indestructible_dinosaur() {
    let s = Scenario::new()
        .hand(P0, &[SAVAGE_ORDER])
        .battlefield(P0, &[CRAW_WURM, HILL_GIANT])
        .library(
            P0,
            &[
                COLOSSAL_DREADMAW,
                SERRA_ANGEL,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .unknown_library(P1, 5)
        .mana(P0, ManaType::Green, 4)
        .build();
    let giant = bf(&s, P0, &HILL_GIANT);
    assert!(try_cast(&s, P0, &SAVAGE_ORDER, vec![], sacrificing(giant)).is_err());
    let wurm = bf(&s, P0, &CRAW_WURM);
    let s = resolve_top(&cast(&s, P0, &SAVAGE_ORDER, vec![], sacrificing(wurm)));
    let dreadmaw = find_in_library(&s, P0, &COLOSSAL_DREADMAW).unwrap();
    let angel = find_in_library(&s, P0, &SERRA_ANGEL).unwrap();
    assert!(
        apply(
            &s,
            GameAction::ChooseObjects {
                player: P0,
                objects: vec![angel]
            },
            &ApplyFlags::NONE
        )
        .is_err()
    );
    let s = choose(&s, P0, vec![dreadmaw]);
    let dreadmaw = bf(&s, P0, &COLOSSAL_DREADMAW);
    assert!(s.has_keyword(dreadmaw, Keyword::Indestructible));
    let s = advance_until(&s, |s| {
        s.turn.active_player == P1 && s.turn.step == Step::End
    });
    assert!(s.has_keyword(dreadmaw, Keyword::Indestructible));
    let s = advance_until(&s, |s| s.turn.active_player == P0 && s.priority.is_some());
    assert!(!s.has_keyword(dreadmaw, Keyword::Indestructible));
}

/// Welcome to . . . cast, chapter I's target chosen (`None` for no target).
fn welcome(target: Option<&OracleId>, library: usize) -> GameState {
    let s = Scenario::new()
        .hand(P0, &[WELCOME_TO_JURASSIC_PARK, DISENCHANT])
        .battlefield(P0, &[WALL_OF_STONE])
        .battlefield(P1, &[BONESPLITTER, ORNITHOPTER, WALL_OF_AIR, HILL_GIANT])
        .graveyard(P0, &[COLOSSAL_DREADMAW, CRAW_WURM, FOREST, FOREST, FOREST])
        .mana(P0, ManaType::Green, 3)
        .mana(P0, ManaType::White, 2)
        .unknown_library(P0, library)
        .unknown_library(P1, library)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &WELCOME_TO_JURASSIC_PARK,
        vec![],
        Payment::from_pool(),
    ));
    let ornithopter = bf(&s, P1, &ORNITHOPTER);
    assert!(
        apply(
            &s,
            GameAction::ChooseTargets {
                player: P0,
                targets: vec![Target::Object(ornithopter)]
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "a noncreature artifact"
    );
    let targets = target.map_or(vec![], |t| vec![Target::Object(bf(&s, P1, t))]);
    choose_targets(&s, P0, targets)
}

/// Chapter I: the artifact is a 0/4 Wall artifact creature with defender,
/// still an Equipment, for as long as you control the Saga.
#[test]
fn welcome_to_jurassic_park_walls_up_an_artifact() {
    let s = welcome(Some(&BONESPLITTER), 0);
    let s = resolve_top(&s);
    let axe = bf(&s, P1, &BONESPLITTER);
    let c = s.characteristics(axe).unwrap();
    assert!(c.types.contains(&CardType::Artifact) && c.types.contains(&CardType::Creature));
    assert!(c.has_subtype("Wall") && c.has_subtype("Equipment"));
    assert_eq!(pt(&s, axe), (0, 4));
    assert!(s.has_keyword(axe, Keyword::Defender));
    let saga = bf(&s, P0, &WELCOME_TO_JURASSIC_PARK);
    let s = resolve_top(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(saga)],
        Payment::from_pool(),
    ));
    let c = s.characteristics(axe).unwrap();
    assert!(!c.types.contains(&CardType::Creature) && !c.has_subtype("Wall"));
}

/// Ruling: the Saga gone before chapter I resolves, it does nothing.
#[test]
fn welcome_to_jurassic_park_gone_first_does_nothing() {
    let s = welcome(Some(&BONESPLITTER), 0);
    let saga = bf(&s, P0, &WELCOME_TO_JURASSIC_PARK);
    let s = settle(&cast(
        &s,
        P0,
        &DISENCHANT,
        vec![Target::Object(saga)],
        Payment::from_pool(),
    ));
    let axe = bf(&s, P1, &BONESPLITTER);
    assert!(
        !s.characteristics(axe)
            .unwrap()
            .types
            .contains(&CardType::Creature)
    );
}

/// Chapters II and III: a hasty 3/3 trampling Dinosaur; then every Wall is
/// destroyed and the Saga returns as Jurassic Park, which gives Dinosaur
/// cards in your graveyard escape and taps for {G} for each Dinosaur.
#[test]
fn welcome_to_jurassic_park_becomes_the_park() {
    let s = resolve_top(&welcome(Some(&BONESPLITTER), 10));
    let s = advance_until(&s, |s| s.turn.number == 3 && !s.stack.is_empty());
    let s = resolve_top(&s);
    let dino = s
        .permanents()
        .find(|o| s.characteristics(o.id).unwrap().has_subtype("Dinosaur"))
        .unwrap()
        .id;
    assert_eq!(pt(&s, dino), (3, 3));
    assert!(s.has_keyword(dino, Keyword::Trample) && s.has_keyword(dino, Keyword::Haste));
    let s = advance_until(&s, |s| s.turn.number == 5 && !s.stack.is_empty());
    assert!(!s.has_keyword(dino, Keyword::Haste));
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &WALL_OF_STONE).is_none());
    assert!(s.find_on_battlefield(P1, &WALL_OF_AIR).is_none());
    assert!(s.find_on_battlefield(P1, &BONESPLITTER).is_none());
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let park = s.find_on_battlefield_named(P0, "Jurassic Park").unwrap();
    assert_eq!(s.object(park).unwrap().controller, P0);

    let i = s
        .characteristics(park)
        .unwrap()
        .abilities
        .iter()
        .position(|a| a.is_mana_ability())
        .unwrap();
    let mut s = activate(&s, P0, park, i, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Green), 1);
    s.players[0].mana_pool.add(ManaType::Green, 5);
    let escape = |card: &OracleId| {
        let id = s.find_in_graveyard(P0, card).unwrap();
        let others: Vec<ObjectId> = s
            .player(P0)
            .graveyard
            .iter()
            .copied()
            .filter(|c| *c != id)
            .collect();
        cast_from(
            &s,
            P0,
            id,
            vec![],
            Payment {
                alternative: Some(AlternativeCost::Escape),
                additional: others[..3]
                    .iter()
                    .map(|c| AdditionalCost::Exile(*c))
                    .collect(),
                ..Payment::from_pool()
            },
        )
    };
    assert!(escape(&CRAW_WURM).is_err(), "not a Dinosaur");
    let s = settle(&escape(&COLOSSAL_DREADMAW).unwrap());
    assert!(s.find_on_battlefield(P0, &COLOSSAL_DREADMAW).is_some());
    assert_eq!(count_type(&s, P0, "Dinosaur"), 2);
}
