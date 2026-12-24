use crate::ids::FYNDHORN_ELVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Fyndhorn Elves: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FYNDHORN_ELVES,
        "Fyndhorn Elves",
        "{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
