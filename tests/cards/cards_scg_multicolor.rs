//! Scourge (SCG): multicolor cards.

use crate::common::*;

use mtg_engine::cards::ids::*;

use mtg_engine::*;

/// Karona, False God: each player has it, untapped, from their upkeep; as it
/// attacks, a type of its controller's choice gets +3/+3.
#[test]
fn karona_changes_hands_each_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[KARONA_FALSE_GOD])
        .battlefield(P1, &[GOBLIN_PIKER])
        .unknown_library(P1, 3)
        .build();
    let (karona, piker) = (bf(&s, P0, &KARONA_FALSE_GOD), bf(&s, P1, &GOBLIN_PIKER));
    let s = attack(&to_declare_attackers(&s), P0, &[karona], P1);
    let s = name(&resolve_top(&s), P0, "Goblin");
    assert_eq!(pt(&s, piker), (5, 4));
    assert_eq!(pt(&s, karona), (5, 5));
    let s = advance_until(&s, |s| s.turn.number == 2 && s.turn.step == Step::Draw);
    let object = s.object(karona).unwrap();
    assert_eq!((object.controller, object.tapped), (P1, false));
    let s = to_declare_attackers(&s);
    assert!(try_declare_attack(&s, P1, &[karona], P0).is_ok());
}

/// Edgewalker: {W}{B} less, off the colored mana only.
#[test]
fn edgewalker_spares_only_colored_mana() {
    let s = Scenario::new()
        .battlefield(P0, &[EDGEWALKER])
        .hand(P0, &[EDGEWALKER, GLORY_SEEKER])
        .mana(P0, ManaType::Colorless, 1)
        .build();
    let from_pool = Payment::from_pool;
    assert!(try_cast(&s, P0, &EDGEWALKER, vec![], from_pool()).is_ok());
    assert!(try_cast(&s, P0, &GLORY_SEEKER, vec![], from_pool()).is_err());
}

/// Bladewing the Risen brings back a Dragon permanent card.
#[test]
fn bladewing_the_risen_returns_a_dragon() {
    let s = Scenario::new()
        .hand(P0, &[BLADEWING_THE_RISEN])
        .graveyard(P0, &[SHIVAN_DRAGON, HILL_GIANT])
        .mana(P0, ManaType::Black, 4)
        .mana(P0, ManaType::Red, 3)
        .build();
    let s = play(&s, P0, &BLADEWING_THE_RISEN, vec![]);
    let dragon = Target::Object(s.find_in_graveyard(P0, &SHIVAN_DRAGON).unwrap());
    let s = if s.pending.is_some() {
        choose_targets(&s, P0, vec![dragon])
    } else {
        s
    };
    let s = option(&resolve_top(&s), P0, 1);
    assert!(s.find_on_battlefield(P0, &SHIVAN_DRAGON).is_some());
}

/// Sliver Overlord gains control of a Sliver, for good.
#[test]
fn sliver_overlord_takes_slivers() {
    let s = Scenario::new()
        .battlefield(P0, &[SLIVER_OVERLORD])
        .battlefield(P1, &[PREDATORY_SLIVER, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let at = |card: &OracleId| {
        let target = vec![Target::Object(bf(&s, P1, card))];
        use_ability(&s, P0, &SLIVER_OVERLORD, "Gain control", target)
    };
    assert!(at(&GRIZZLY_BEARS).is_err());
    let s = resolve_top(&at(&PREDATORY_SLIVER).unwrap());
    assert!(s.find_on_battlefield(P0, &PREDATORY_SLIVER).is_some());
}
