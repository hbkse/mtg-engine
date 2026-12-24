use crate::ids::ELVISH_MYSTIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Elvish Mystic: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_MYSTIC,
        "Elvish Mystic",
        "{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
