//! Behaviour tests for the colorless Avacyn Restored (AVR) cards and lands.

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

fn stats(s: &GameState, id: ObjectId) -> (Option<i32>, Option<i32>) {
    (s.power(id), s.toughness(id))
}

fn named(s: &GameState, p: PlayerId, name: &str) -> usize {
    s.permanents()
        .filter(|o| o.controller == p && o.card.name == name)
        .count()
}

/// Angelic Armaments, Bladed Bracers, Tormentor's Trident and Vanguard's
/// Shield on a creature.
#[test]
fn equipment_changes_the_equipped_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS, DOOMED_TRAVELER])
        .attached(P0, &ANGELIC_ARMAMENTS, P0, &GRIZZLY_BEARS)
        .attached(P0, &BLADED_BRACERS, P0, &DOOMED_TRAVELER)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let t = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    assert_eq!(stats(&s, b), (Some(4), Some(4)));
    assert!(s.has_keyword(b, Keyword::Flying));
    assert!(s.characteristics(b).unwrap().has_subtype("Angel"));
    assert_eq!(stats(&s, t), (Some(2), Some(2)));
    assert!(s.has_keyword(t, Keyword::Vigilance), "a Human");
    let s = Scenario::new()
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &BLADED_BRACERS, P0, &GRIZZLY_BEARS)
        .attached(P0, &TORMENTORS_TRIDENT, P0, &GRIZZLY_BEARS)
        .attached(P0, &VANGUARDS_SHIELD, P0, &GRIZZLY_BEARS)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert_eq!(stats(&s, b), (Some(6), Some(6)));
    assert!(
        !s.has_keyword(b, Keyword::Vigilance),
        "not a Human or Angel"
    );
}

#[test]
fn tormentors_trident_forces_an_attack() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &TORMENTORS_TRIDENT, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    assert!(try_declare_attack(&s, P0, &[], P1).is_err());
}

/// Conjurer's Closet: blink a creature at your end step.
#[test]
fn conjurers_closet_blinks_a_creature() {
    let s = Scenario::new()
        .battlefield(P0, &[CONJURERS_CLOSET, DOOMED_TRAVELER])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| {
        matches!(s.pending, Some(Decision::TriggerTargets { .. }))
    });
    let t = s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap();
    let s = choose_targets(&s, P0, vec![Target::Object(t)]);
    let s = resolve_top(&s);
    let s = option(&s, P0, 1);
    let s = settle(&s);
    assert!(s.find_on_battlefield(P0, &DOOMED_TRAVELER).is_some());
    assert_ne!(
        s.find_on_battlefield(P0, &DOOMED_TRAVELER),
        Some(t),
        "a new object"
    );
}

/// Gallows at Willow Hill: tap three Humans; the victim's controller gets a Spirit.
#[test]
fn gallows_at_willow_hill_destroys_and_gives_a_spirit() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[
                GALLOWS_AT_WILLOW_HILL,
                DOOMED_TRAVELER,
                KRUIN_STRIKER,
                CHAMPION_OF_LAMBHOLT,
            ],
        )
        .battlefield(P1, &[SERRA_ANGEL])
        .mana(P0, ManaType::Colorless, 3)
        .build();
    let g = s.find_on_battlefield(P0, &GALLOWS_AT_WILLOW_HILL).unwrap();
    let angel = s.find_on_battlefield(P1, &SERRA_ANGEL).unwrap();
    let humans = vec![
        s.find_on_battlefield(P0, &DOOMED_TRAVELER).unwrap(),
        s.find_on_battlefield(P0, &KRUIN_STRIKER).unwrap(),
        s.find_on_battlefield(P0, &CHAMPION_OF_LAMBHOLT).unwrap(),
    ];
    let i = ability_index(&s, g, "Destroy target creature");
    let s = settle(
        &activate(
            &s,
            P0,
            g,
            i,
            vec![Target::Object(angel)],
            Payment {
                additional: vec![AdditionalCost::Tap(humans)],
                ..Payment::from_pool()
            },
        )
        .unwrap(),
    );
    assert!(s.find_on_battlefield(P1, &SERRA_ANGEL).is_none());
    assert_eq!(named(&s, P1, "Spirit Token"), 1);
}

/// Haunted Guardian and Narstad Scrapper: bodies.
#[test]
fn haunted_guardian_and_narstad_scrapper() {
    let s = Scenario::new()
        .battlefield(P0, &[HAUNTED_GUARDIAN, NARSTAD_SCRAPPER])
        .mana(P0, ManaType::Colorless, 2)
        .build();
    let g = s.find_on_battlefield(P0, &HAUNTED_GUARDIAN).unwrap();
    let n = s.find_on_battlefield(P0, &NARSTAD_SCRAPPER).unwrap();
    assert!(s.has_keyword(g, Keyword::Defender) && s.has_keyword(g, Keyword::FirstStrike));
    let i = ability_index(&s, n, "+1/+0");
    let s = settle(&activate(&s, P0, n, i, vec![], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, n), (Some(4), Some(3)));
}

/// Moonsilver Spear: first strike and an Angel whenever it attacks.
#[test]
fn moonsilver_spear_makes_an_angel_when_equipped_creature_attacks() {
    let s = Scenario::new()
        .step(Step::DeclareAttackers)
        .battlefield(P0, &[GRIZZLY_BEARS])
        .attached(P0, &MOONSILVER_SPEAR, P0, &GRIZZLY_BEARS)
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    assert!(s.has_keyword(b, Keyword::FirstStrike));
    let s = settle(&attack(&s, P0, &[b], P1));
    assert_eq!(named(&s, P0, "Angel Token"), 1);
}

/// Otherworld Atlas: charge counters, then everyone draws that many.
#[test]
fn otherworld_atlas_draws_for_each_charge_counter() {
    let s = Scenario::new()
        .battlefield(P0, &[OTHERWORLD_ATLAS])
        .counters(
            P0,
            &OTHERWORLD_ATLAS,
            CounterKind::Named("charge".into()),
            2,
        )
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let a = s.find_on_battlefield(P0, &OTHERWORLD_ATLAS).unwrap();
    let draw = ability_index(&s, a, "draws a card for each charge counter");
    let s = settle(&activate(&s, P0, a, draw, vec![], Payment::default()).unwrap());
    assert_eq!((s.player(P0).hand.len(), s.player(P1).hand.len()), (2, 2));
    let s = Scenario::new().battlefield(P0, &[OTHERWORLD_ATLAS]).build();
    let a = s.find_on_battlefield(P0, &OTHERWORLD_ATLAS).unwrap();
    let put = ability_index(&s, a, "Put a charge counter");
    let s = settle(&activate(&s, P0, a, put, vec![], Payment::default()).unwrap());
    assert_eq!(
        s.object(a)
            .unwrap()
            .counter(&CounterKind::Named("charge".into())),
        1
    );
}

/// The two Scrolls.
#[test]
fn scrolls_of_avacyn_and_griselbrand() {
    for (angel, life) in [(true, 25), (false, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[SCROLL_OF_AVACYN])
            .battlefield(P0, &[if angel { SERRA_ANGEL } else { GRIZZLY_BEARS }])
            .mana(P0, ManaType::Colorless, 1)
            .unknown_library(P0, 5)
            .build();
        let sc = s.find_on_battlefield(P0, &SCROLL_OF_AVACYN).unwrap();
        let i = ability_index(&s, sc, "Draw a card");
        let s = settle(&activate(&s, P0, sc, i, vec![], Payment::from_pool()).unwrap());
        assert_eq!(s.player(P0).life, life);
        assert_eq!(s.player(P0).hand.len(), 1);
    }
    for (demon, life) in [(true, 17), (false, 20)] {
        let s = Scenario::new()
            .battlefield(P0, &[SCROLL_OF_GRISELBRAND])
            .battlefield(P0, &[if demon { SOULCAGE_FIEND } else { GRIZZLY_BEARS }])
            .hand(P1, &[SHOCK])
            .mana(P0, ManaType::Colorless, 1)
            .build();
        let sc = s.find_on_battlefield(P0, &SCROLL_OF_GRISELBRAND).unwrap();
        let i = ability_index(&s, sc, "discards a card");
        let s = settle(
            &activate(
                &s,
                P0,
                sc,
                i,
                vec![Target::Player(P1)],
                Payment::from_pool(),
            )
            .unwrap(),
        );
        assert_eq!(s.player(P1).life, life);
        assert!(s.player(P1).hand.is_empty());
    }
}

/// Vessel of Endless Rest: tuck a graveyard card; taps for any color.
#[test]
fn vessel_of_endless_rest_tucks_a_graveyard_card() {
    let s = Scenario::new()
        .hand(P0, &[VESSEL_OF_ENDLESS_REST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .mana(P0, ManaType::Colorless, 3)
        .unknown_library(P1, 3)
        .build();
    let bears = s.find_in_graveyard(P1, &GRIZZLY_BEARS).unwrap();
    let s = resolve_top(&cast(
        &s,
        P0,
        &VESSEL_OF_ENDLESS_REST,
        vec![],
        Payment::from_pool(),
    ));
    let s = choose_targets(&s, P0, vec![Target::Object(bears)]);
    let s = settle(&s);
    assert!(s.find_in_graveyard(P1, &GRIZZLY_BEARS).is_none());
    assert!(find_in_library(&s, P1, &GRIZZLY_BEARS).is_some());
}

/// Alchemist's Refuge, Desolate Lighthouse, Seraph Sanctuary, Slayers'
/// Stronghold.
#[test]
fn the_avacyn_restored_lands() {
    // Seraph Sanctuary: life when it enters.
    let s = Scenario::new().hand(P0, &[SERAPH_SANCTUARY]).build();
    let s = settle(&play_land(&s, P0, &SERAPH_SANCTUARY));
    assert_eq!(s.player(P0).life, 21);
    // Slayers' Stronghold.
    let s = Scenario::new()
        .battlefield(P0, &[SLAYERS_STRONGHOLD, GRIZZLY_BEARS])
        .mana(P0, ManaType::Red, 1)
        .mana(P0, ManaType::White, 1)
        .build();
    let l = s.find_on_battlefield(P0, &SLAYERS_STRONGHOLD).unwrap();
    let b = s.find_on_battlefield(P0, &GRIZZLY_BEARS).unwrap();
    let i = ability_index(&s, l, "gains vigilance and haste");
    let s = settle(&activate(&s, P0, l, i, vec![Target::Object(b)], Payment::from_pool()).unwrap());
    assert_eq!(stats(&s, b), (Some(4), Some(2)));
    assert!(s.has_keyword(b, Keyword::Vigilance) && s.has_keyword(b, Keyword::Haste));
    // Desolate Lighthouse loots.
    let s = Scenario::new()
        .battlefield(P0, &[DESOLATE_LIGHTHOUSE])
        .library(P0, &[FOREST])
        .hand(P0, &[SHOCK])
        .mana(P0, ManaType::Colorless, 1)
        .mana(P0, ManaType::Blue, 1)
        .mana(P0, ManaType::Red, 1)
        .build();
    let l = s.find_on_battlefield(P0, &DESOLATE_LIGHTHOUSE).unwrap();
    let i = ability_index(&s, l, "Draw a card, then discard");
    let s = settle(&activate(&s, P0, l, i, vec![], Payment::from_pool()).unwrap());
    let s = if s.pending.is_some() {
        let c = s.find_in_hand(P0, &SHOCK).unwrap();
        choose(&s, P0, vec![c])
    } else {
        s
    };
    assert_eq!(s.player(P0).graveyard.len(), 1);
    // Alchemist's Refuge: the activation is accepted.
    let s = Scenario::new()
        .battlefield(P0, &[ALCHEMISTS_REFUGE])
        .mana(P0, ManaType::Green, 1)
        .mana(P0, ManaType::Blue, 1)
        .build();
    let r = s.find_on_battlefield(P0, &ALCHEMISTS_REFUGE).unwrap();
    let i = ability_index(&s, r, "as though they had flash");
    assert!(activate(&s, P0, r, i, vec![], Payment::from_pool()).is_ok());
}
