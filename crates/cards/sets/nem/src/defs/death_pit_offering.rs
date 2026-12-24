use crate::helpers::*;
use crate::ids::DEATH_PIT_OFFERING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Death Pit Offering: When this enchantment enters, sacrifice all creatures you control.
// Creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATH_PIT_OFFERING, "Death Pit Offering", "{2}{B}{B}")
        .with_ability(
            Ability::when_enters(Effect::sacrifice(
                Objects::Matching(creatures_you_control()),
            ))
            .with_text("When this enchantment enters, sacrifice all creatures you control."),
        )
        .with_ability(Ability::anthem(creatures_you_control(), 2, 2))
}
