use crate::ids::KATARA_THE_FEARLESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Katara, the Fearless: If a triggered ability of an Ally you control triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATARA_THE_FEARLESS,
        "Katara, the Fearless",
        "{G}{W}{U}",
        &["Human", "Warrior", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent().subtype("Ally").you_control(),
        cause: None,
    }))
}
