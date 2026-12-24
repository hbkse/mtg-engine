use crate::ids::LEAF_GILDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Leaf Gilder: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAF_GILDER,
        "Leaf Gilder",
        "{1}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
