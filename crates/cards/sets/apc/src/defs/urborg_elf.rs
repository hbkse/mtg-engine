use crate::ids::URBORG_ELF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Urborg Elf: {T}: Add {B}, {G}, or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(URBORG_ELF, "Urborg Elf", "{1}{G}", &["Elf", "Druid"], 1, 1)
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Green,
            ManaType::Blue,
        ]))
}
