//! Behaviour tests for the nonbasic land Secrets of Strixhaven (SOS)
//! cards: each test plays or activates the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

#[test]
fn petrified_hamlet() {
    // Choose a land card name as its enters trigger resolves: those lands'
    // non-mana abilities are locked, and they tap for {C}.
    let s = Scenario::new()
        .hand(P0, &[PETRIFIED_HAMLET])
        .battlefield(P1, &[FOREST])
        .build();
    let s = play_land(&s, P0, &PETRIFIED_HAMLET);
    let s = resolve_top(&s);
    assert!(matches!(
        s.pending,
        Some(Decision::EffectChoice {
            choice: EffectChoice::CardName { .. },
            ..
        })
    ));
    assert!(
        apply(
            &s,
            GameAction::ChooseName {
                player: P0,
                name: "Savannah Lions".into()
            },
            &ApplyFlags::NONE
        )
        .is_err(),
        "not a land card name"
    );
    let s = name(&s, P0, "Forest");
    let forest = s.find_on_battlefield(P1, &FOREST).unwrap();
    let abilities = s.abilities_of(forest);
    assert_eq!(abilities.len(), 2, "its own and {{T}}: Add {{C}}");
}

fn bf(s: &GameState, p: PlayerId, card: &OracleId) -> ObjectId {
    s.find_on_battlefield(p, card)
        .unwrap_or_else(|| panic!("{card} not on {p}'s battlefield"))
}

fn pool(s: &GameState, p: PlayerId) -> Vec<ManaType> {
    s.player(p).mana_pool.units.iter().map(|u| u.kind).collect()
}

#[test]
fn slow_lands() {
    for (land, colors) in [
        (DEATHCAP_GLADE, [ManaType::Black, ManaType::Green]),
        (DREAMROOT_CASCADE, [ManaType::Green, ManaType::Blue]),
        (SHATTERED_SANCTUM, [ManaType::White, ManaType::Black]),
        (STORMCARVED_COAST, [ManaType::Blue, ManaType::Red]),
        (SUNDOWN_PASS, [ManaType::Red, ManaType::White]),
    ] {
        // One other land (the opponent's don't count): it enters tapped.
        let s = Scenario::new()
            .battlefield(P0, &[FOREST])
            .battlefield(P1, &[FOREST, FOREST])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        assert!(s.object(bf(&s, P0, &land)).unwrap().tapped, "{land}");
        // Two other lands: untapped, and it taps for either color.
        let s = Scenario::new()
            .battlefield(P0, &[FOREST, FOREST])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        let id = bf(&s, P0, &land);
        assert!(!s.object(id).unwrap().tapped, "{land}");
        // Ability 0 is the enters-tapped replacement.
        for c in colors {
            let s = activate_for_mana(&s, P0, id, 1, Payment::default(), c).unwrap();
            assert_eq!(pool(&s, P0), vec![c]);
        }
    }
}

#[test]
fn surveil_lands() {
    for (land, colors) in [
        (FIELDS_OF_STRIFE, [ManaType::Red, ManaType::White]),
        (FORUM_OF_AMITY, [ManaType::White, ManaType::Black]),
        (PARADOX_GARDENS, [ManaType::Green, ManaType::Blue]),
        (SPECTACLE_SUMMIT, [ManaType::Blue, ManaType::Red]),
        (TITANS_GRAVE, [ManaType::Black, ManaType::Green]),
    ] {
        // It enters tapped, even with other lands.
        let s = Scenario::new()
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .hand(P0, std::slice::from_ref(&land))
            .build();
        let s = play_land(&s, P0, &land);
        assert!(s.object(bf(&s, P0, &land)).unwrap().tapped, "{land}");

        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&land))
            .library(P0, &[SAVANNAH_LIONS, FOREST])
            .mana(P0, colors[0], 1)
            .mana(P0, colors[1], 1)
            .mana(P0, ManaType::Colorless, 2)
            .build();
        let id = bf(&s, P0, &land);
        // Ability 0 is the enters-tapped replacement.
        for c in colors {
            let s = activate_for_mana(&s, P0, id, 1, Payment::default(), c).unwrap();
            assert_eq!(pool(&s, P0).len(), 5);
        }
        // {2}{A}{B}, {T}: Surveil 1.
        let s = resolve_top(&activate(&s, P0, id, 2, vec![], Payment::from_pool()).unwrap());
        assert!(s.object(id).unwrap().tapped);
        let top = s.player(P0).library[0];
        let s = choose(&s, P0, vec![top]);
        assert!(s.find_in_graveyard(P0, &SAVANNAH_LIONS).is_some(), "{land}");
    }
}

#[test]
fn great_hall_of_the_biblioplex() {
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_HALL_OF_THE_BIBLIOPLEX, SAVANNAH_LIONS])
        .hand(P0, &[QUICK_STUDY, BEAR_CUB])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .build();
    let hall = bf(&s, P0, &GREAT_HALL_OF_THE_BIBLIOPLEX);
    let s1 = activate(&s, P0, hall, 0, vec![], Payment::default()).unwrap();
    assert_eq!(pool(&s1, P0), vec![ManaType::Colorless]);

    // {T}, Pay 1 life: one mana of any color, only for instants and sorceries.
    let s2 = activate_for_mana(&s, P0, hall, 1, Payment::default(), ManaType::Green).unwrap();
    assert_eq!(s2.player(P0).life, 19);
    let units = &s2.player(P0).mana_pool.units;
    assert_eq!(units[0].kind, ManaType::Green);
    assert!(units[0].restriction.is_some());
    let s2 = Scenario::new().mana(P0, ManaType::Colorless, 1).add_to(&s2);
    assert!(
        try_cast(&s2, P0, &BEAR_CUB, vec![], Payment::from_pool()).is_err(),
        "not for a creature spell"
    );

    // {5}: a 2/4 Wizard creature that's still a land, with the pump trigger.
    let s = Scenario::new().mana(P0, ManaType::Blue, 8).add_to(&s);
    let s = resolve_top(&activate(&s, P0, hall, 2, vec![], Payment::from_pool()).unwrap());
    let c = s.characteristics(hall).unwrap();
    assert!(c.types.contains(&CardType::Creature));
    assert!(c.types.contains(&CardType::Land));
    assert!(c.subtypes.contains(&"Wizard".to_string()));
    assert_eq!((s.power(hall), s.toughness(hall)), (Some(2), Some(4)));
    let s = resolve_top(&cast(&s, P0, &QUICK_STUDY, vec![], Payment::from_pool()));
    assert_eq!((s.power(hall), s.toughness(hall)), (Some(3), Some(4)));
    let s = resolve_top(&s);
    // The pump ends with the turn; the creature doesn't.
    let s = advance_until(&s, |s| s.turn.active_player == P1);
    assert_eq!((s.power(hall), s.toughness(hall)), (Some(2), Some(4)));
}

#[test]
fn great_hall_of_the_biblioplex_already_a_creature() {
    // Already a creature: activating it again does nothing.
    let s = Scenario::new()
        .battlefield(P0, &[GREAT_HALL_OF_THE_BIBLIOPLEX])
        .mana(P0, ManaType::Blue, 10)
        .build();
    let hall = bf(&s, P0, &GREAT_HALL_OF_THE_BIBLIOPLEX);
    let s = resolve_top(&activate(&s, P0, hall, 2, vec![], Payment::from_pool()).unwrap());
    let effects = s.continuous_effects.len();
    let s = resolve_top(&activate(&s, P0, hall, 2, vec![], Payment::from_pool()).unwrap());
    assert_eq!(s.continuous_effects.len(), effects, "no new effect");
    assert_eq!((s.power(hall), s.toughness(hall)), (Some(2), Some(4)));
}

#[test]
fn skycoach_waypoint() {
    let s = Scenario::new()
        .battlefield(P0, &[SKYCOACH_WAYPOINT, LANDSCAPE_PAINTER_VIBRANT_IDEA])
        .mana(P0, ManaType::Blue, 3)
        .build();
    let waypoint = bf(&s, P0, &SKYCOACH_WAYPOINT);
    let painter = bf(&s, P0, &LANDSCAPE_PAINTER_VIBRANT_IDEA);
    let s1 = activate(&s, P0, waypoint, 0, vec![], Payment::default()).unwrap();
    assert_eq!(s1.player(P0).mana_pool.total(), 4, "{{T}}: Add {{C}}");
    assert!(!is_prepared(&s, painter));
    let s = resolve_top(
        &activate(
            &s,
            P0,
            waypoint,
            1,
            vec![Target::Object(painter)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    assert!(is_prepared(&s, painter));
}

#[test]
fn terramorphic_expanse() {
    let s = Scenario::new()
        .battlefield(P0, &[TERRAMORPHIC_EXPANSE])
        .library(P0, &[SAVANNAH_LIONS, FOREST, SAVANNAH_LIONS])
        .build();
    let expanse = bf(&s, P0, &TERRAMORPHIC_EXPANSE);
    let s = resolve_top(&activate(&s, P0, expanse, 0, vec![], Payment::default()).unwrap());
    assert!(s.find_in_graveyard(P0, &TERRAMORPHIC_EXPANSE).is_some());
    let forest = s
        .player(P0)
        .library
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.oracle_id == Some(FOREST))
        .unwrap();
    let s = choose(&s, P0, vec![forest]);
    let forest = bf(&s, P0, &FOREST);
    assert!(s.object(forest).unwrap().tapped);
    assert_eq!(s.player(P0).library.len(), 2);
}
