use crate::ids::GLISTENER_ELF;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Glistener Elf: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLISTENER_ELF,
        "Glistener Elf",
        "{G}",
        &["Phyrexian", "Elf", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Infect])
}
