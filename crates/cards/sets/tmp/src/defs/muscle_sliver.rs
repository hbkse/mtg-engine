use crate::ids::MUSCLE_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Muscle Sliver: All Sliver creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUSCLE_SLIVER, "Muscle Sliver", "{1}{G}", &["Sliver"], 1, 1)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().subtype("Sliver"),
            1,
            1,
        ))
}
