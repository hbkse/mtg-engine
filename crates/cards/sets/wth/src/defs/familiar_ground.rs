use crate::helpers::*;
use crate::ids::FAMILIAR_GROUND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Familiar Ground: Each creature you control can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FAMILIAR_GROUND, "Familiar Ground", "{2}{G}").with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::MaxBlockers(1),
        }),
    )
}
