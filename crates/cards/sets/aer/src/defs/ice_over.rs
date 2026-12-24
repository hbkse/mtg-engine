use crate::helpers::*;
use crate::ids::ICE_OVER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ice Over: Enchant artifact or creature
// Enchanted permanent doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ICE_OVER, "Ice Over", "{1}{U}", artifact_or_creature()).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }),
    )
}
