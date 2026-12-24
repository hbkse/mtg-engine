use crate::ids::ETHERIUM_ABOMINATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Etherium Abomination: Unearth {1}{U}{B} ({1}{U}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERIUM_ABOMINATION,
        "Etherium Abomination",
        "{3}{U}{B}",
        &["Horror"],
        4,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::unearth("{1}{U}{B}"))
}
