use crate::ids::RIGHTEOUS_CAUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Righteous Cause: Whenever a creature attacks, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RIGHTEOUS_CAUSE, "Righteous Cause", "{3}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a creature attacks, you gain 1 life."),
    )
}
