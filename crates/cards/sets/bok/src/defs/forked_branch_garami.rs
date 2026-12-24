use crate::ids::FORKED_BRANCH_GARAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Forked-Branch Garami: Soulshift 4, soulshift 4 (When this creature dies, you may return up to two target Spirit cards with mana value 4 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORKED_BRANCH_GARAMI,
        "Forked-Branch Garami",
        "{3}{G}{G}",
        &["Spirit"],
        4,
        4,
    )
    .with_ability(Ability::soulshift(4))
    .with_ability(Ability::soulshift(4))
}
