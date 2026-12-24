//! Level up (keyword ability 702.87) and leveler cards (rule 711).

use crate::common::*;
use mtg_engine::*;

/// A {0} 1/1 leveler: "Level up {1}. LEVEL 2-6: 3/3 first strike.
/// LEVEL 7+: 4/4 double strike."
fn leveler() -> CardDefinition {
    CardDefinition::creature(
        OracleId::new("test-leveler"),
        "Leveler",
        "{0}",
        &["Human"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{1}"))
    .level_band(
        2,
        Some(6),
        3,
        3,
        vec![Ability::Keyword(Keyword::FirstStrike)],
    )
    .level_band(7, None, 4, 4, vec![Ability::Keyword(Keyword::DoubleStrike)])
}

fn level_up(s: &GameState, id: ObjectId) -> GameState {
    let s = activate(s, P0, id, 0, vec![], Payment::from_pool()).unwrap();
    resolve_top(&s)
}

fn levels(s: &GameState, id: ObjectId) -> u32 {
    let level = mtg_engine::mechanics::level_up::level();
    s.object(id)
        .unwrap()
        .counters
        .get(&level)
        .copied()
        .unwrap_or(0)
}

/// Rules 702.87a, 711.2a-b, 711.5: below the first band it has its printed
/// P/T; each band sets base P/T and grants its abilities.
#[test]
fn rule_711_2a_level_bands() {
    let s = Scenario::new()
        .permanent(P0, leveler())
        .mana(P0, ManaType::Colorless, 7)
        .build();
    let id = s.find_on_battlefield_named(P0, "Leveler").unwrap();
    let s = level_up(&s, id);
    assert_eq!(levels(&s, id), 1);
    assert_eq!(s.power(id), Some(1));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
    let s = level_up(&s, id);
    assert_eq!(s.power(id), Some(3));
    assert!(s.has_keyword(id, Keyword::FirstStrike));
    let mut s = s;
    for _ in 0..5 {
        s = level_up(&s, id);
    }
    assert_eq!(levels(&s, id), 7);
    assert_eq!(s.power(id), Some(4));
    assert_eq!(s.toughness(id), Some(4));
    assert!(s.has_keyword(id, Keyword::DoubleStrike));
    assert!(!s.has_keyword(id, Keyword::FirstStrike));
}

/// Rule 702.87a: "Level up only as a sorcery."
#[test]
fn rule_702_87a_level_up_only_as_a_sorcery() {
    let s = Scenario::new()
        .permanent(P0, leveler())
        .mana(P0, ManaType::Colorless, 1)
        .step(Step::Upkeep)
        .build();
    let id = s.find_on_battlefield_named(P0, "Leveler").unwrap();
    assert!(activate(&s, P0, id, 0, vec![], Payment::from_pool()).is_err());
}

/// Rule 702.87a: "each creature you control with level up" names the
/// keyword.
#[test]
fn rule_702_87a_with_level_up_filter() {
    let s = Scenario::new()
        .permanent(P0, leveler())
        .battlefield(P0, &[crate::cards::ids::GRIZZLY_BEARS])
        .build();
    let id = s.find_on_battlefield_named(P0, "Leveler").unwrap();
    let f = ObjectFilter::creature().with_keyword_ability(KeywordAbility::LevelUp, true);
    assert_eq!(s.objects_matching(&f, P0, None), vec![id]);
}
