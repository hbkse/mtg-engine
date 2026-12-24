use crate::ids::STABILIZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Stabilizer: Players can't cycle cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STABILIZER, "Stabilizer", "{2}").with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::in_zone(FilterZone::Any))
            .only_cycling_abilities(),
    ))
}
