use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Super State: the enchanted creature is a 9/9 with four keywords; its last
/// ability has no other opponent to deal damage to.
#[test]
fn super_state_makes_a_nine_nine_with_four_keywords() {
    let s = Scenario::new()
        .hand(P0, &[SUPER_STATE])
        .battlefield(P0, &[GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let giant = bf(&s, P1, &HILL_GIANT);
    assert!(
        try_cast(
            &s,
            P0,
            &SUPER_STATE,
            vec![Target::Object(giant)],
            Payment::from_pool()
        )
        .is_err()
    );
    let s = play(&s, P0, &SUPER_STATE, vec![Target::Object(bears)]);
    assert_eq!(pt(&s, bears), (9, 9));
    for k in [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Trample,
        Keyword::Haste,
    ] {
        assert!(s.has_keyword(bears, k));
    }
    let s = resolve_stack(&hit_unblocked(&s, bears));
    assert_eq!(s.player(P1).life, 11);
}

/// Stardew Valley: {2}, {T}, tap a creature: a Food token.
#[test]
fn stardew_valley_taps_a_creature_for_a_food() {
    let s = Scenario::new()
        .battlefield(P0, &[STARDEW_VALLEY, GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let valley = bf(&s, P0, &STARDEW_VALLEY);
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let i = ability_index(&s, valley, "Food");
    let s = resolve_top(&activate(&s, P0, valley, i, vec![], tapping(&[bears])).unwrap());
    assert!(s.find_on_battlefield_named(P0, "Food Token").is_some());
    assert!(s.object(bears).unwrap().tapped && s.object(valley).unwrap().tapped);
}

/// Stardew Valley: draw a card, then the other player may take the
/// permanent, for good; only as a sorcery.
#[test]
fn stardew_valley_offers_a_permanent_to_the_other_player() {
    let build = |step| {
        Scenario::new()
            .step(step)
            .battlefield(P0, &[STARDEW_VALLEY, SOL_RING])
            .battlefield(P1, &[MIND_STONE])
            .unknown_library(P0, 5)
            .unknown_library(P1, 5)
            .mana(P0, ManaType::Colorless, 3)
            .build()
    };
    let gift = |s: &GameState, id| {
        use_ability(
            s,
            P0,
            &STARDEW_VALLEY,
            "gain control",
            vec![Target::Object(id)],
        )
    };
    let combat = build(Step::BeginningOfCombat);
    assert!(gift(&combat, bf(&combat, P0, &SOL_RING)).is_err());
    let s = build(Step::PrecombatMain);
    assert!(gift(&s, bf(&s, P1, &MIND_STONE)).is_err());
    let ring = bf(&s, P0, &SOL_RING);
    let asked = resolve_top(&gift(&s, ring).unwrap());
    assert_eq!(asked.player(P0).hand.len(), 1);
    let refused = option(&asked, P1, 0);
    assert_eq!(refused.object(ring).unwrap().controller, P0);
    let taken = option(&asked, P1, 1);
    let later = advance_until(&taken, |s| {
        s.turn.number == 2 && s.turn.step == Step::Upkeep
    });
    assert_eq!(later.object(ring).unwrap().controller, P1);
}
