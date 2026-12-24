use crate::ids::DRUID_OF_THE_COWL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Druid of the Cowl: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUID_OF_THE_COWL,
        "Druid of the Cowl",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
