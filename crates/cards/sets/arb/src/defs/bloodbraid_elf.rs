use crate::ids::BLOODBRAID_ELF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Bloodbraid Elf: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODBRAID_ELF,
        "Bloodbraid Elf",
        "{2}{R}{G}",
        &["Elf", "Berserker"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::cascade())
}
