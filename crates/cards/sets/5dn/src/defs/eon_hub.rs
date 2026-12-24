use crate::ids::EON_HUB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::turn::Step;

// Eon Hub: Players skip their upkeep steps.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EON_HUB, "Eon Hub", "{5}").with_ability(Ability::Static(
        StaticAbility::SkipStep {
            who: Who::Any,
            step: Step::Upkeep,
        },
    ))
}
