use crate::ids::SINEW_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sinew Sliver: All Sliver creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SINEW_SLIVER, "Sinew Sliver", "{1}{W}", &["Sliver"], 1, 1)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().subtype("Sliver"),
            1,
            1,
        ))
}
