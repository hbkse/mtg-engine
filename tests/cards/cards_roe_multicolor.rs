//! Behaviour tests for the multicolor Rise of the Eldrazi (ROE) cards: each
//! test activates or casts the card and checks the result against its
//! oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn loyalty(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .unwrap()
        .counters
        .get(&CounterKind::Loyalty)
        .copied()
        .unwrap_or(0)
}

/// Sarkhan the Mad 0: reveal the top card, put it into your hand, and he
/// deals damage to himself equal to its mana value (losing that much
/// loyalty).
#[test]
fn sarkhan_the_mad_zero_reveals_and_hurts_himself() {
    for (top, cost) in [(HILL_GIANT, 4), (FOREST, 0)] {
        let s = Scenario::new()
            .battlefield(P0, &[SARKHAN_THE_MAD])
            .library(P0, &[top.clone(), FOREST])
            .build();
        let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
        assert_eq!(loyalty(&s, sarkhan), 7);
        let i = ability_index(&s, sarkhan, "Reveal the top card");
        let s = resolve_top(&activate(&s, P0, sarkhan, i, vec![], Payment::default()).unwrap());
        assert!(s.find_in_hand(P0, &top).is_some());
        assert_eq!(loyalty(&s, sarkhan), 7 - cost);
    }
}

/// Sarkhan the Mad 0: at mana value 7 or more he dies from his own damage.
#[test]
fn sarkhan_the_mad_can_kill_himself() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MAD])
        .library(P0, &[ULAMOGS_CRUSHER, FOREST])
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
    let i = ability_index(&s, sarkhan, "Reveal the top card");
    let s = resolve_top(&activate(&s, P0, sarkhan, i, vec![], Payment::default()).unwrap());
    assert!(s.find_on_battlefield(P0, &SARKHAN_THE_MAD).is_none());
}

/// Sarkhan the Mad -2: the target creature's controller sacrifices it, then
/// that player creates a 5/5 red Dragon with flying.
#[test]
fn sarkhan_the_mad_minus_two_swaps_a_creature_for_a_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MAD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sarkhan, "sacrifices it");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sarkhan,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_none());
    let dragon = s
        .battlefield
        .iter()
        .copied()
        .find(|id| s.object(*id).unwrap().card.name == "Dragon Token")
        .unwrap();
    assert_eq!(s.object(dragon).unwrap().controller, P1);
    assert_eq!((s.power(dragon), s.toughness(dragon)), (Some(5), Some(5)));
    assert!(s.has_keyword(dragon, Keyword::Flying));
    assert_eq!(loyalty(&s, sarkhan), 5);
}

/// Sarkhan the Mad -2 ruling: if its controller can't sacrifice it (Tajuru
/// Preserver), the ability still resolves and they get the Dragon.
#[test]
fn sarkhan_the_mad_minus_two_still_gives_the_dragon_against_tajuru_preserver() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MAD])
        .battlefield(P1, &[GRIZZLY_BEARS, TAJURU_PRESERVER])
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sarkhan, "sacrifices it");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sarkhan,
            i,
            vec![Target::Object(bears)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &GRIZZLY_BEARS).is_some());
    assert!(
        s.battlefield
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Dragon Token")
    );
}

/// Sarkhan the Mad -2 ruling: with the target gone, no Dragon.
#[test]
fn sarkhan_the_mad_minus_two_with_an_illegal_target_makes_no_dragon() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MAD])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P1, &[MURDER])
        .mana(P1, ManaType::Black, 3)
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
    let bears = s.find_on_battlefield(P1, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, sarkhan, "sacrifices it");
    let s = activate(
        &s,
        P0,
        sarkhan,
        i,
        vec![Target::Object(bears)],
        Payment::default(),
    )
    .unwrap();
    let s = act(&s, GameAction::pass(P0));
    let s = resolve_stack(&cast(
        &s,
        P1,
        &MURDER,
        vec![Target::Object(bears)],
        Payment::from_pool(),
    ));
    assert!(
        !s.battlefield
            .iter()
            .any(|id| s.object(*id).unwrap().card.name == "Dragon Token")
    );
}

/// Sarkhan the Mad -4: each Dragon creature you control deals damage equal to
/// its power to the target player.
#[test]
fn sarkhan_the_mad_minus_four_fires_every_dragon() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SARKHAN_THE_MAD, PARDIC_DRAGON, PARDIC_DRAGON, GRIZZLY_BEARS],
        )
        .battlefield(P1, &[PARDIC_DRAGON])
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
    let i = ability_index(&s, sarkhan, "Each Dragon");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sarkhan,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(s.player(P1).life, 12, "two 4-power Dragons of yours");
    assert_eq!(loyalty(&s, sarkhan), 3);
}

// ----- Rulings -----------------------------------------------------------------

/// Sarkhan the Mad −4: "Each Dragon creature you control deals damage" is
/// one instruction, so the Dragons deal their damage at the same time (one
/// damage event, rules 120.4a / 603.2c): the opponent's Angelheart Vial
/// triggers once, for the total.
#[test]
fn sarkhan_the_mad_dragons_deal_damage_at_once() {
    let s = Scenario::new()
        .battlefield(P0, &[SARKHAN_THE_MAD, PARDIC_DRAGON, PARDIC_DRAGON])
        .battlefield(P1, &[ANGELHEART_VIAL])
        .build();
    let sarkhan = s.find_on_battlefield(P0, &SARKHAN_THE_MAD).unwrap();
    let vial = s.find_on_battlefield(P1, &ANGELHEART_VIAL).unwrap();
    let i = ability_index(&s, sarkhan, "Each Dragon");
    let t = resolve_top(
        &activate(
            &s,
            P0,
            sarkhan,
            i,
            vec![Target::Player(P1)],
            Payment::default(),
        )
        .unwrap(),
    );
    assert_eq!(t.player(P1).life, 12);
    assert_eq!(t.stack.len(), 1, "one Angelheart Vial trigger");
    let t = option(&resolve_top(&t), P1, 1);
    assert_eq!(
        t.object(vial)
            .unwrap()
            .counters
            .get(&CounterKind::Named("charge".into()))
            .copied(),
        Some(8)
    );
}
