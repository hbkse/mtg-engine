use crate::ids::MIGHT_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Might Sliver: All Sliver creatures get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIGHT_SLIVER, "Might Sliver", "{4}{G}", &["Sliver"], 2, 2)
        .with_ability(Ability::anthem(
            ObjectFilter::creature().subtype("Sliver"),
            2,
            2,
        ))
}
