use crate::ids::LAVA_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lava Serpent: Haste
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVA_SERPENT,
        "Lava Serpent",
        "{5}{R}",
        &["Elemental", "Serpent"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::cycling("{2}"))
}
