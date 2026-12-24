//! Behaviour tests for the colorless Lorwyn Eclipsed Commander (ECC) cards: each test casts,
//! activates, triggers or attacks with the card and checks the result
//! against its oracle text and rulings.

use crate::common::*;
use mtg_engine::cards::ids::*;
use mtg_engine::*;

/// Wickersmith's Tools: "Whenever one or more -1/-1 counters are put on a
/// creature, put a charge counter on this artifact."
#[test]
fn wickersmiths_tools_get_a_charge_for_each_creature() {
    let s = plenty(Scenario::new(), P0)
        .hand(P0, &[PUNCTURE_BLAST, VILLAGE_PILLAGERS])
        .battlefield(P0, &[WICKERSMITHS_TOOLS])
        .battlefield(P1, &[SERRA_ANGEL, HILL_GIANT])
        .build();
    let tools = bf(&s, P0, &WICKERSMITHS_TOOLS);
    let angel = bf(&s, P1, &SERRA_ANGEL);
    let charges = |s: &GameState| {
        s.object(tools)
            .unwrap()
            .counter(&CounterKind::from_key("charge"))
    };
    let one = resolve_stack(&cast(
        &s,
        P0,
        &PUNCTURE_BLAST,
        vec![Target::Object(angel)],
        Payment::from_pool(),
    ));
    assert_eq!(charges(&one), 1, "three counters at once");
    let two = resolve_stack(&cast(
        &s,
        P0,
        &VILLAGE_PILLAGERS,
        vec![],
        Payment::from_pool(),
    ));
    assert_eq!(charges(&two), 2, "one for each creature");
}

/// Wickersmith's Tools: "{T}: Add one mana of any color"; "{5}, {T},
/// Sacrifice this artifact: Create X tapped 2/2 colorless Scarecrow
/// artifact creature tokens, where X is the number of charge counters on
/// this artifact."
#[test]
fn wickersmiths_tools_become_tapped_scarecrows() {
    let s = plenty(Scenario::new(), P0)
        .battlefield(P0, &[WICKERSMITHS_TOOLS])
        .counters(P0, &WICKERSMITHS_TOOLS, CounterKind::from_key("charge"), 3)
        .build();
    let tools = bf(&s, P0, &WICKERSMITHS_TOOLS);
    let i = s
        .abilities_of(tools)
        .iter()
        .position(|a| matches!(a, Ability::Activated(a) if a.mana_ability))
        .unwrap();
    let mana = activate_for_mana(&s, P0, tools, i, Payment::default(), ManaType::Red).unwrap();
    assert!(mana.object(tools).unwrap().tapped);
    let i = ability_index(&s, tools, "Create X tapped");
    let s = activate(&s, P0, tools, i, vec![], Payment::from_pool()).unwrap();
    assert!(s.find_in_graveyard(P0, &WICKERSMITHS_TOOLS).is_some());
    let s = resolve_top(&s);
    let scarecrows: Vec<_> = s.permanents().filter(|o| o.card.is_token).collect();
    assert_eq!(scarecrows.len(), 3);
    assert!(scarecrows.iter().all(|o| o.tapped));
    assert_eq!(pt(&s, scarecrows[0].id), (2, 2));
}
