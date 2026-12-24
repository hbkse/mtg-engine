use crate::ids::LLANOWAR_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Llanowar Dead: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_DEAD,
        "Llanowar Dead",
        "{B}{G}",
        &["Zombie", "Elf"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Black))
}
