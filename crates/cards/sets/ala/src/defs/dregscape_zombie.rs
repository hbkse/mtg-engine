use crate::ids::DREGSCAPE_ZOMBIE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Dregscape Zombie: Unearth {B} ({B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREGSCAPE_ZOMBIE,
        "Dregscape Zombie",
        "{1}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(Ability::unearth("{B}"))
}
