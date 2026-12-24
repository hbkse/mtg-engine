//! Duskmourn: House of Horror Commander (DSC) white cards.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

fn plus(s: &GameState, id: ObjectId) -> u32 {
    s.object(id).unwrap().counter(&CounterKind::PlusOnePlusOne)
}

fn is_enchantment(s: &GameState, id: ObjectId) -> bool {
    s.characteristics(id)
        .unwrap()
        .types
        .contains(&CardType::Enchantment)
}

/// Redress Fate: "Return all artifact and enchantment cards from your
/// graveyard to the battlefield." Only yours, and only those.
#[test]
fn redress_fate_returns_your_artifacts_and_enchantments() {
    let s = Scenario::new()
        .hand(P0, &[REDRESS_FATE])
        .graveyard(P0, &[SOL_RING, GLORIOUS_ANTHEM, GRIZZLY_BEARS, ORNITHOPTER])
        .graveyard(P1, &[SOL_RING])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = play(&s, P0, &REDRESS_FATE, vec![]);
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
    assert!(s.find_on_battlefield(P0, &GLORIOUS_ANTHEM).is_some());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P0, &GRIZZLY_BEARS).is_some());
    assert!(s.find_in_graveyard(P1, &SOL_RING).is_some());
}

/// Redress Fate's ruling: "If an Aura is being put onto the battlefield at
/// the same time as a creature, that Aura can't enchant that creature", and
/// with nothing to enchant it stays in the graveyard.
#[test]
fn redress_fate_leaves_an_aura_with_nothing_to_enchant() {
    let s = Scenario::new()
        .hand(P0, &[REDRESS_FATE])
        .graveyard(P0, &[PACIFISM, ORNITHOPTER])
        .mana(P0, ManaType::White, 8)
        .build();
    let s = play(&s, P0, &REDRESS_FATE, vec![]);
    assert!(s.pending.is_none());
    assert!(s.find_on_battlefield(P0, &ORNITHOPTER).is_some());
    assert!(s.find_in_graveyard(P0, &PACIFISM).is_some());
}

/// Redress Fate: "Miracle {3}{W}": drawn as the first card of the turn, it's
/// cast for {3}{W} as the trigger resolves.
#[test]
fn redress_fate_has_miracle() {
    let s = Scenario::new()
        .turn(3)
        .step(Step::Upkeep)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[SOL_RING])
        .library(P0, &[REDRESS_FATE])
        .unknown_library(P0, 5)
        .unknown_library(P1, 5)
        .build();
    let s = advance_until(&s, |s| s.pending.is_some());
    assert!(matches!(s.pending, Some(Decision::Miracle { .. })));
    let s = resolve_top(&option(&s, P0, 1));
    let card = s.find_in_hand(P0, &REDRESS_FATE).unwrap();
    let pay = Payment {
        alternative: Some(AlternativeCost::Miracle),
        ..Payment::tap(&s.find_all_on_battlefield(P0, &PLAINS))
    };
    let s = resolve_top(&cast_from(&s, P0, card, vec![], pay).unwrap());
    assert!(s.find_on_battlefield(P0, &SOL_RING).is_some());
}

/// Secret Arcade: "Nonland permanents you control and permanent spells you
/// control are enchantments in addition to their other types." Not lands,
/// not an opponent's, not instants.
#[test]
fn secret_arcade_makes_your_nonland_permanents_and_permanent_spells_enchantments() {
    let s = Scenario::new()
        .battlefield(
            P0,
            &[SECRET_ARCADE_DUSTY_PARLOR, GRIZZLY_BEARS, SOL_RING, FOREST],
        )
        .unlocked(P0, &SECRET_ARCADE_DUSTY_PARLOR, &[SplitHalf::Left])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[HILL_GIANT, LIGHTNING_BOLT])
        .mana(P0, ManaType::Red, 5)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    assert!(is_enchantment(&s, bears));
    assert!(s.is_creature(bears), "in addition to its other types");
    assert!(is_enchantment(&s, bf(&s, P0, &SOL_RING)));
    assert!(!is_enchantment(&s, bf(&s, P0, &FOREST)));
    assert!(!is_enchantment(&s, bf(&s, P1, &GRIZZLY_BEARS)));
    let giant = s.find_in_hand(P0, &HILL_GIANT).unwrap();
    assert!(!is_enchantment(&s, giant), "not a card in hand");
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    assert!(is_enchantment(&s, spell_at(&s, 0)));
    let s = cast(
        &s,
        P0,
        &LIGHTNING_BOLT,
        vec![Target::Player(P1)],
        Payment::from_pool(),
    );
    assert!(
        !is_enchantment(&s, spell_at(&s, 1)),
        "an instant isn't a permanent spell"
    );
}

/// Dusty Parlor: "Whenever you cast an enchantment spell, put a number of
/// +1/+1 counters equal to that spell's mana value on up to one target
/// creature."
#[test]
fn dusty_parlor_counts_the_enchantment_spells_mana_value() {
    let s = Scenario::new()
        .battlefield(P0, &[SECRET_ARCADE_DUSTY_PARLOR, GRIZZLY_BEARS])
        .unlocked(P0, &SECRET_ARCADE_DUSTY_PARLOR, &[SplitHalf::Right])
        .hand(P0, &[GLORIOUS_ANTHEM, HILL_GIANT])
        .mana(P0, ManaType::White, 3)
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    // With only the Parlor unlocked, a creature spell is no enchantment.
    let giant = play(&s, P0, &HILL_GIANT, vec![]);
    assert!(giant.stack.is_empty() && giant.pending.is_none());
    let s = cast(&s, P0, &GLORIOUS_ANTHEM, vec![], Payment::from_pool());
    let none = resolve_top(&choose_targets(&s, P0, vec![]));
    assert_eq!(plus(&none, bears), 0, "up to one");
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 3);
    assert_eq!(s.stack.len(), 1, "before the spell resolves");
}

/// Both doors together: a creature spell is an enchantment spell as it's
/// cast.
#[test]
fn secret_arcade_and_dusty_parlor_work_together() {
    let s = Scenario::new()
        .battlefield(P0, &[SECRET_ARCADE_DUSTY_PARLOR, GRIZZLY_BEARS])
        .unlocked(P0, &SECRET_ARCADE_DUSTY_PARLOR, &SplitHalf::BOTH)
        .hand(P0, &[HILL_GIANT])
        .mana(P0, ManaType::Red, 4)
        .build();
    let bears = bf(&s, P0, &GRIZZLY_BEARS);
    let s = cast(&s, P0, &HILL_GIANT, vec![], Payment::from_pool());
    let s = resolve_top(&choose_targets(&s, P0, vec![Target::Object(bears)]));
    assert_eq!(plus(&s, bears), 4);
}
