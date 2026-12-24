use crate::ids::VIZIER_OF_REMEDIES;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vizier of Remedies: If one or more -1/-1 counters would be put on a creature you control, that many -1/-1 counters minus one are put on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_REMEDIES,
        "Vizier of Remedies",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::CountersPut {
            on: ObjectFilter::creature().you_control(),
            counter: Some(CounterKind::MinusOneMinusOne),
            by: Who::Any,
            on_players: None,
        },
        instead: Instead::Plus(Amount::Fixed(-1)),
    }))
}
