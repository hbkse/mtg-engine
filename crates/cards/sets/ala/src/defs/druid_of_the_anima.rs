use crate::ids::DRUID_OF_THE_ANIMA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Druid of the Anima: {T}: Add {R}, {G}, or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUID_OF_THE_ANIMA,
        "Druid of the Anima",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Red,
        ManaType::Green,
        ManaType::White,
    ]))
}
