use crate::ids::WARDEN_OF_GEOMETRIES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Colorless;

// Warden of Geometries: Vigilance
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDEN_OF_GEOMETRIES,
        "Warden of Geometries",
        "{4}",
        &["Eldrazi", "Drone"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::tap_for_mana(Colorless))
}
