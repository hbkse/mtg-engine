use crate::ids::COLLECTOR_OUPHE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Collector Ouphe: Activated abilities of artifacts can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLLECTOR_OUPHE,
        "Collector Ouphe",
        "{1}{G}",
        &["Ouphe"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )))
}
