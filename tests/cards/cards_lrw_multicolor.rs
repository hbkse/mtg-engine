//! Behaviour tests for the multicolor Lorwyn (LRW) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn settle(s: &GameState) -> GameState {
    let mut s = s.clone();
    while !s.stack.is_empty() && s.pending.is_none() {
        s = resolve_top(&s);
    }
    s
}

/// Brion Stoutarm: "Lifelink. {R}, {T}, Sacrifice another creature: Brion
/// Stoutarm deals damage equal to the sacrificed creature's power to target
/// player or planeswalker."
#[test]
fn brion_stoutarm_sacrifices_a_creature_for_damage() {
    let s = Scenario::new()
        .battlefield(P0, &[BRION_STOUTARM, HILL_GIANT])
        .mana(P0, ManaType::Red, 1)
        .build();
    let brion = s.find_on_battlefield(P0, &BRION_STOUTARM).unwrap();
    let giant = s.find_on_battlefield(P0, &HILL_GIANT).unwrap();
    assert!(s.has_keyword(brion, Keyword::Lifelink));
    let i = ability_index(&s, brion, "Sacrifice another creature");
    let pay = |c: ObjectId| Payment {
        additional: vec![AdditionalCost::Sacrifice(c)],
        ..Payment::from_pool()
    };
    assert!(
        activate(&s, P0, brion, i, vec![Target::Player(P1)], pay(brion)).is_err(),
        "another creature"
    );
    let s = resolve_top(&activate(&s, P0, brion, i, vec![Target::Player(P1)], pay(giant)).unwrap());
    assert_eq!(s.player(P1).life, 17);
    assert_eq!(s.player(P0).life, 23, "lifelink");
}

/// Doran, the Siege Tower: "Each creature assigns combat damage equal to its
/// toughness rather than its power."
#[test]
fn doran_makes_creatures_deal_damage_equal_to_toughness() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[DORAN_THE_SIEGE_TOWER])
        .build();
    let doran = s.find_on_battlefield(P0, &DORAN_THE_SIEGE_TOWER).unwrap();
    assert_eq!(s.power(doran), Some(0), "power is unchanged");
    let s = attack(&s, P0, &[doran], P1);
    let s = advance_until(&s, |s| s.turn.step == Step::End);
    assert_eq!(s.player(P1).life, 15);
}

/// Gaddock Teeg: noncreature spells with mana value 4 or greater, or with {X}
/// in their costs, can't be cast.
#[test]
fn gaddock_teeg_stops_expensive_and_x_noncreature_spells() {
    let s = Scenario::new()
        .battlefield(P0, &[GADDOCK_TEEG])
        .hand(P0, &[ROOTGRAPPLE, HURRICANE, SHOCK, HILL_GIANT])
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Green, 5)
        .build();
    assert!(
        try_cast(
            &s,
            P0,
            &ROOTGRAPPLE,
            vec![Target::Object(
                s.find_on_battlefield(P0, &GADDOCK_TEEG).unwrap()
            )],
            Payment::from_pool()
        )
        .is_err(),
        "mana value 5"
    );
    let hurricane = s.find_in_hand(P0, &HURRICANE).unwrap();
    assert!(
        apply(
            &s,
            GameAction::cast(P0, hurricane)
                .payment(Payment::from_pool())
                .x(1)
                .build(),
            &ApplyFlags::NONE
        )
        .is_err(),
        "{{X}} in the cost"
    );
    assert!(
        try_cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool()
        )
        .is_ok(),
        "mana value 1"
    );
    assert!(
        try_cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool()).is_ok(),
        "a creature spell"
    );
}

/// Horde of Notions: "{W}{U}{B}{R}{G}: You may play target Elemental card from
/// your graveyard without paying its mana cost."
#[test]
fn horde_of_notions_replays_an_elemental_from_the_graveyard() {
    let s = Scenario::new()
        .battlefield(P0, &[HORDE_OF_NOTIONS])
        .graveyard(P0, &[SMOKEBRAIDER, GRIZZLY_BEARS])
        .mana(P0, ManaType::White, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::Green, 1)
        .build();
    let horde = s.find_on_battlefield(P0, &HORDE_OF_NOTIONS).unwrap();
    assert!(
        s.has_keyword(horde, Keyword::Vigilance)
            && s.has_keyword(horde, Keyword::Trample)
            && s.has_keyword(horde, Keyword::Haste)
    );
    let braider = s.find_in_graveyard(P0, &SMOKEBRAIDER).unwrap();
    let bears = s.find_in_graveyard(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, horde, "play target Elemental card");
    assert!(
        activate(
            &s,
            P0,
            horde,
            i,
            vec![Target::Object(bears)],
            Payment::from_pool()
        )
        .is_err(),
        "not an Elemental"
    );
    let s = resolve_top(
        &activate(
            &s,
            P0,
            horde,
            i,
            vec![Target::Object(braider)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    // The free cast is offered; cast it.
    let s = match &s.pending {
        Some(Decision::EffectChoice {
            choice: EffectChoice::CastIfAble { .. },
            ..
        }) => {
            let card = s.find_in_graveyard(P0, &SMOKEBRAIDER).unwrap();
            act(&s, GameAction::cast(P0, card).payment(free()).build())
        }
        _ => s,
    };
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &SMOKEBRAIDER).is_some());
}

/// Nath of the Gilt-Leaf: "At the beginning of your upkeep, you may have target
/// opponent discard a card at random. Whenever an opponent discards a card, you
/// may create a 1/1 green Elf Warrior creature token."
#[test]
fn nath_makes_a_token_whenever_an_opponent_discards() {
    for yes in [true, false] {
        let s = Scenario::new()
            .battlefield(P0, &[NATH_OF_THE_GILT_LEAF])
            .hand(P0, &[SPLITTING_HEADACHE])
            .hand(P1, &[FOREST, ISLAND])
            .mana(P0, ManaType::Black, 4)
            .build();
        let s = cast_mode(
            &s,
            P0,
            &SPLITTING_HEADACHE,
            vec![Target::Player(P1)],
            Payment::from_pool(),
            Some(0),
        );
        let mut s = s;
        let mut guard = 0;
        while (!s.stack.is_empty() || s.pending.is_some()) && guard < 8 {
            s = match &s.pending {
                Some(Decision::EffectChoice {
                    choice: EffectChoice::Optional { .. },
                    ..
                }) => option(&s, P0, usize::from(yes)),
                _ => resolve_top(&s),
            };
            guard += 1;
        }
        let tokens = s
            .permanents()
            .filter(|o| o.controller == P0 && o.card.name == "Elf Warrior Token")
            .count();
        assert_eq!(
            tokens,
            if yes { 2 } else { 0 },
            "one trigger per card discarded"
        );
    }
}

#[test]
fn nath_may_make_an_opponent_discard_at_random_on_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[NATH_OF_THE_GILT_LEAF])
        .hand(P1, &[FOREST])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let hand_before = s.player(P1).hand.len();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
            || (s.turn.number == 3 && s.turn.step == Step::Draw)
    });
    let s = if matches!(s.pending, Some(Decision::TriggerTargets { .. })) {
        choose_targets(&s, P0, vec![Target::Player(P1)])
    } else {
        s
    };
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(
        s.player(P1).hand.len() < hand_before + 1,
        "one fewer than it would have"
    );
}

/// Sygg, River Guide: islandwalk, and "{1}{W}: Target Merfolk you control gains
/// protection from the color of your choice until end of turn."
#[test]
fn sygg_river_guide_protects_a_merfolk() {
    let s = Scenario::new()
        .battlefield(P0, &[SYGG_RIVER_GUIDE])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .active_player(P0)
        .mana(P0, ManaType::White, 2)
        .build();
    let sygg = s.find_on_battlefield(P0, &SYGG_RIVER_GUIDE).unwrap();
    assert!(s.has_keyword(sygg, Keyword::Islandwalk));
    let mountain = s.find_on_battlefield(P1, &MOUNTAIN).unwrap();
    let i = ability_index(&s, sygg, "protection from the color");
    let s = resolve_top(
        &activate(
            &s,
            P0,
            sygg,
            i,
            vec![Target::Object(sygg)],
            Payment::from_pool(),
        )
        .unwrap(),
    );
    let s = option(&s, P0, 3); // red
    let s = act(&s, GameAction::pass(P0));
    assert!(
        try_cast(
            &s,
            P1,
            &LIGHTNING_BOLT,
            vec![Target::Object(sygg)],
            Payment::tap(&[mountain])
        )
        .is_err(),
        "protection from red"
    );
}

/// Wort, Boggart Auntie: "Fear. At the beginning of your upkeep, you may return
/// target Goblin card from your graveyard to your hand."
#[test]
fn wort_returns_a_goblin_card_on_your_upkeep() {
    let s = Scenario::new()
        .battlefield(P0, &[WORT_BOGGART_AUNTIE])
        .graveyard(P0, &[EXILED_BOGGART, GRIZZLY_BEARS])
        .graveyard(P1, &[HILL_GIANT])
        .unknown_library(P0, 6)
        .unknown_library(P1, 6)
        .build();
    let wort = s.find_on_battlefield(P0, &WORT_BOGGART_AUNTIE).unwrap();
    assert!(s.has_keyword(wort, Keyword::Fear));
    let boggart = s.find_in_graveyard(P0, &EXILED_BOGGART).unwrap();
    let s = advance_until(&s, |s| {
        s.turn.number == 3 && matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let s = choose_targets(&s, P0, vec![Target::Object(boggart)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    assert!(s.find_in_hand(P0, &EXILED_BOGGART).is_some());
}

/// Wydwen, the Biting Gale: "Flash. Flying. {U}{B}, Pay 1 life: Return Wydwen
/// to its owner's hand."
#[test]
fn wydwen_returns_to_hand_for_life() {
    let s = Scenario::new()
        .battlefield(P0, &[WYDWEN_THE_BITING_GALE])
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Black, 1)
        .build();
    let w = s.find_on_battlefield(P0, &WYDWEN_THE_BITING_GALE).unwrap();
    assert!(s.has_keyword(w, Keyword::Flash) && s.has_keyword(w, Keyword::Flying));
    let i = ability_index(&s, w, "Return Wydwen");
    let s = resolve_top(&activate(&s, P0, w, i, vec![], Payment::from_pool()).unwrap());
    assert!(s.find_in_hand(P0, &WYDWEN_THE_BITING_GALE).is_some());
    assert_eq!(s.player(P0).life, 19);
}
