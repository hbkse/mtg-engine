use crate::ids::MELIRA_SYLVOK_OUTCAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Melira, Sylvok Outcast: You can't get poison counters.
// Creatures you control can't have -1/-1 counters put on them.
// Creatures your opponents control lose infect.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MELIRA_SYLVOK_OUTCAST,
        "Melira, Sylvok Outcast",
        "{1}{G}",
        &["Human", "Scout"],
        2,
        2,
    )
    .legendary()
    // Rules 122.1f / 101.2.
    .with_ability(Ability::Static(StaticAbility::cant_get_counters(
        Who::You,
        Some(CounterKind::poison()),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_have_counters(
        ObjectFilter::creature().you_control(),
        Some(CounterKind::MinusOneMinusOne),
    )))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature().opponent_controls(),
        changes: CharacteristicChanges {
            lose_keywords: vec![Keyword::Infect],
            ..Default::default()
        },
    }))
}
