use crate::ids::WOLF_COVE_VILLAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Wolf Cove Villager: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLF_COVE_VILLAGER,
        "Wolf Cove Villager",
        "{W}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .with_ability(Ability::enters_tapped())
}
