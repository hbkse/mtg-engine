use crate::ids::PERENNIAL_BEHEMOTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Perennial Behemoth: You may play lands from your graveyard.
// Unearth {G}{G} ({G}{G}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERENNIAL_BEHEMOTH,
        "Perennial Behemoth",
        "{5}",
        &["Beast"],
        2,
        7,
    )
    .also_type(CardType::Artifact)
    // Rule 305.1: playing a land from another zone.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::unearth("{G}{G}"))
}
