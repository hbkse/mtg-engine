//! Behaviour tests for the lands of Teenage Mutant Ninja Turtles Eternal
//! (TMC).

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Big Apple, 3 a.m.: enters tapped with a color chosen, taps for it, and
/// makes a Rat for {5}.
#[test]
fn big_apple_taps_for_the_chosen_color_and_makes_a_rat() {
    let s = Scenario::new()
        .hand(P0, &[BIG_APPLE_3_A_M])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = play_land(&s, P0, &BIG_APPLE_3_A_M);
    // The colors in the order white, blue, black, red, green.
    let s = option(&s, P0, 3);
    let land = bf(&s, P0, &BIG_APPLE_3_A_M);
    assert!(s.object(land).unwrap().tapped);
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && s.turn.step == Step::PrecombatMain
    });
    let mana = s
        .abilities_of(land)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.text.is_none()))
        .unwrap();
    let s = activate(&s, P0, land, mana, vec![], Payment::default()).unwrap();
    assert_eq!(s.player(P0).mana_pool.total(), 1);
    assert_eq!(s.player(P0).mana_pool.get(ManaType::Red), 1);

    let s = Scenario::new()
        .battlefield(P0, &[BIG_APPLE_3_A_M])
        .mana(P0, ManaType::Colorless, 5)
        .build();
    let s = resolve_top(&use_ability(&s, P0, &BIG_APPLE_3_A_M, "Rat", vec![]).unwrap());
    let rat = s.find_on_battlefield_named(P0, "Rat Token").unwrap();
    assert_eq!(pt(&s, rat), (1, 1));
    assert_eq!(
        s.permanents()
            .filter(|o| o.card.name == "Rat Token")
            .count(),
        1
    );
}

/// Hidden Hideout: enters tapped; without a commander its first ability makes
/// no mana (ruling); {2}, {T} gives lifelink to a creature with any counter.
#[test]
fn hidden_hideout_shelters_a_creature_with_a_counter() {
    let s = Scenario::new().hand(P0, &[HIDDEN_HIDEOUT]).build();
    let s = play_land(&s, P0, &HIDDEN_HIDEOUT);
    assert!(s.object(bf(&s, P0, &HIDDEN_HIDEOUT)).unwrap().tapped);

    let s = Scenario::new()
        .battlefield(P0, &[HIDDEN_HIDEOUT, GRIZZLY_BEARS, HILL_GIANT])
        .counters(P0, &GRIZZLY_BEARS, CounterKind::Named("stun".into()), 1)
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let lifelink = |card| {
        let id = bf(&s, P0, &card);
        let targets = vec![Target::Object(id)];
        let s = use_ability(&s, P0, &HIDDEN_HIDEOUT, "lifelink", targets)?;
        Ok::<_, InvalidAction>(resolve_top(&s).has_keyword(id, Keyword::Lifelink))
    };
    assert!(lifelink(HILL_GIANT).is_err());
    assert!(lifelink(GRIZZLY_BEARS).unwrap());
}
