use crate::ids::KAMI_OF_EMPTY_GRAVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Kami of Empty Graves: Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_EMPTY_GRAVES,
        "Kami of Empty Graves",
        "{3}{B}",
        &["Spirit"],
        4,
        1,
    )
    .with_ability(Ability::soulshift(3))
}
