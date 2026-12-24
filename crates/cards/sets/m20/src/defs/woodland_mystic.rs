use crate::ids::WOODLAND_MYSTIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Woodland Mystic: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_MYSTIC,
        "Woodland Mystic",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
