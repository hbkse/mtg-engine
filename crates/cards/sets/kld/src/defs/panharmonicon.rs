use crate::ids::PANHARMONICON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Panharmonicon: If an artifact or creature entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PANHARMONICON, "Panharmonicon", "{4}").with_ability(Ability::Static(
        StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::permanent().you_control(),
            cause: Some(EventFilter::enters(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
            )),
        },
    ))
}
