use crate::ids::DRUIDS_FAMILIAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Druid's Familiar: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, each of those creatures gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUIDS_FAMILIAR,
        "Druid's Familiar",
        "{3}{G}",
        &["Bear"],
        2,
        2,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_get(2, 2))
}
