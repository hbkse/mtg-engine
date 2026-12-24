//! Behaviour tests for the red Judgment (JUD) cards: each test
//! puts the card in a position and checks it does what its oracle text says.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Target {
    Target::Object(id)
}

/// Book Burning: each player is asked; one taking 6 damage is enough.
#[test]
fn book_burning_asks_every_player() {
    let s = Scenario::new()
        .hand(P0, &[BOOK_BURNING])
        .unknown_library(P1, 8)
        .mana(P0, ManaType::Red, 2)
        .build();
    let s = resolve_top(&cast(
        &s,
        P0,
        &BOOK_BURNING,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    ));
    let s = option(&s, P0, 1);
    let taken = option(&s, P1, 0);
    assert_eq!(taken.player(P1).life, 14);
    assert!(taken.player(P1).graveyard.is_empty());
    assert_eq!(option(&s, P1, 1).player(P1).graveyard.len(), 6);
}

/// Firecat Blitz: flashed back with X Mountains; the Cats go at the end
/// step.
#[test]
fn firecat_blitz_flashes_back_with_mountains() {
    let s = Scenario::new()
        .graveyard(P0, &[FIRECAT_BLITZ])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, FOREST])
        .mana(P0, ManaType::Red, 2)
        .build();
    let card = s.find_in_graveyard(P0, &FIRECAT_BLITZ).unwrap();
    let mountains = s.objects_matching(&ObjectFilter::permanent().subtype("Mountain"), P0, None);
    let paid = Payment {
        alternative: Some(AlternativeCost::Flashback),
        additional: mountains
            .iter()
            .map(|m| AdditionalCost::Sacrifice(*m))
            .collect(),
        ..Payment::from_pool()
    };
    let s = act(&s, GameAction::cast(P0, card).x(2).payment(paid).build());
    let s = resolve_top(&s);
    let cats = ObjectFilter::creature().subtype("Cat").subtype("Elemental");
    let there = s.objects_matching(&cats, P0, None);
    assert_eq!(there.len(), 2);
    assert!(s.has_keyword(there[0], Keyword::Haste));
    let s = through_end_step(&s);
    assert!(s.objects_matching(&cats, P0, None).is_empty());
}

/// Infectious Rage: back onto a creature it can enchant, or it stays in the
/// graveyard.
#[test]
fn infectious_rage_spreads_to_a_creature_it_can_enchant() {
    for (other, returns) in [(AIR_ELEMENTAL, true), (AVEN_SMOKEWEAVER, false)] {
        let s = Scenario::new()
            .battlefield(P1, &[HILL_GIANT, other.clone()])
            .attached(P0, &INFECTIOUS_RAGE, P1, &HILL_GIANT)
            .hand(P0, &[MURDER])
            .mana(P0, ManaType::Black, 3)
            .build();
        let giant = s.find_on_battlefield(P1, &HILL_GIANT).unwrap();
        let next = s.find_on_battlefield(P1, &other).unwrap();
        let s = cast(&s, P0, &MURDER, vec![obj(giant)], Payment::from_pool());
        let s = resolve_stack(&s);
        let aura = s.find_on_battlefield(P0, &INFECTIOUS_RAGE);
        assert_eq!(aura.is_some(), returns);
        if let Some(aura) = aura {
            assert_eq!(s.object(aura).unwrap().attached_to, Some(next));
        }
    }
}

/// Lightning Surge: at threshold, 6 that can't be prevented.
#[test]
fn lightning_surge_cannot_be_prevented_at_threshold() {
    for (cards, life) in [(6, 20), (7, 14)] {
        let s = Scenario::new()
            .battlefield(P1, &[SOLITARY_CONFINEMENT])
            .battlefield(P0, &[PHANTOM_NOMAD])
            .counters(P0, &PHANTOM_NOMAD, CounterKind::PlusOnePlusOne, 2)
            .hand(P0, &[LIGHTNING_SURGE])
            .graveyard(P0, &vec![FOREST; cards])
            .mana(P0, ManaType::Red, 5)
            .build();
        let phantom = s.find_on_battlefield(P0, &PHANTOM_NOMAD).unwrap();
        let s = resolve_top(&cast(
            &s,
            P0,
            &LIGHTNING_SURGE,
            vec![obj(phantom)],
            Payment::from_pool(),
        ));
        assert_eq!(
            s.find_on_battlefield(P0, &PHANTOM_NOMAD).is_some(),
            life == 20
        );
    }
}

/// Planar Chaos: the caster flips; a spell is countered on a loss.
#[test]
fn planar_chaos_flips_for_every_spell() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let s = Scenario::new()
            .seed(seed)
            .battlefield(P0, &[PLANAR_CHAOS])
            .hand(P0, &[SHOCK])
            .mana(P0, ManaType::Red, 1)
            .build();
        let s = cast(
            &s,
            P0,
            &SHOCK,
            vec![Target::Player(P1)],
            Payment::from_pool(),
        );
        seen.insert(resolve_stack(&s).player(P1).life);
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [18, 20]);
}

/// Shaman's Trance: their graveyard is yours to play from, flashback too,
/// and not theirs any more.
#[test]
fn shamans_trance_borrows_the_other_graveyard() {
    let s = Scenario::new()
        .hand(P0, &[SHAMANS_TRANCE])
        .graveyard(P1, &[FIREBOLT, COFFIN_PURGE])
        .mana(P0, ManaType::Red, 8)
        .mana(P1, ManaType::Black, 1)
        .build();
    let firebolt = s.find_in_graveyard(P1, &FIREBOLT).unwrap();
    let purge = s.find_in_graveyard(P1, &COFFIN_PURGE).unwrap();
    let flashback = || Payment {
        alternative: Some(AlternativeCost::Flashback),
        ..Payment::from_pool()
    };
    let at = |p| vec![Target::Player(p)];
    assert!(cast_from(&s, P0, firebolt, at(P1), flashback()).is_err());
    let s = cast(&s, P0, &SHAMANS_TRANCE, vec![], Payment::from_pool());
    let s = resolve_top(&s);
    let theirs = act(&s, GameAction::pass(P0));
    assert!(cast_from(&theirs, P1, purge, vec![obj(firebolt)], flashback()).is_err());
    let s = resolve_top(&cast_from(&s, P0, firebolt, at(P1), flashback()).unwrap());
    assert_eq!(s.player(P1).life, 18);
    assert_eq!(exiled_owned_by(&s, P1).len(), 1);
}

/// Soulgorger Orgg: the life lost comes back, however much changed since.
#[test]
fn soulgorger_orgg_gives_the_life_back() {
    let s = Scenario::new()
        .hand(P0, &[SOULGORGER_ORGG, MURDER])
        .life(P0, 15)
        .mana(P0, ManaType::Red, 5)
        .mana(P0, ManaType::Black, 3)
        .build();
    let red = Payment::from_pool().with_pool((0..5).collect());
    let s = resolve_stack(&cast(&s, P0, &SOULGORGER_ORGG, vec![], red));
    assert_eq!(s.player(P0).life, 1);
    let it = s.find_on_battlefield(P0, &SOULGORGER_ORGG).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    assert_eq!(resolve_stack(&s).player(P0).life, 15);
}

/// Worldgorger Dragon: everything else away, and back.
#[test]
fn worldgorger_dragon_swallows_your_board() {
    let s = Scenario::new()
        .hand(P0, &[WORLDGORGER_DRAGON, MURDER])
        .battlefield(P0, &[FOREST, GRIZZLY_BEARS])
        .battlefield(P1, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 6)
        .mana(P0, ManaType::Black, 3)
        .build();
    let red = Payment::from_pool().with_pool((0..6).collect());
    let s = resolve_stack(&cast(&s, P0, &WORLDGORGER_DRAGON, vec![], red));
    assert_eq!(s.exile.len(), 2);
    assert!(s.find_on_battlefield(P1, &HILL_GIANT).is_some());
    let it = s.find_on_battlefield(P0, &WORLDGORGER_DRAGON).unwrap();
    let s = cast(&s, P0, &MURDER, vec![obj(it)], Payment::from_pool());
    let s = resolve_stack(&s);
    assert!(s.find_on_battlefield(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_on_battlefield(P0, &FOREST).is_some());
}
