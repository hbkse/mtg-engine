use crate::ids::LEONIN_SHIKARI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;

// Leonin Shikari: You may activate equip abilities any time you could cast an instant.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_SHIKARI,
        "Leonin Shikari",
        "{1}{W}",
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EquipAtInstantSpeed))
}
