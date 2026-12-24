use crate::helpers::*;
use crate::ids::KARADOR_GHOST_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Karador, Ghost Chieftain: This spell costs {1} less to cast for each creature card in your graveyard.
// Once during each of your turns, you may cast a creature spell from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARADOR_GHOST_CHIEFTAIN,
        "Karador, Ghost Chieftain",
        "{5}{W}{B}{G}",
        &["Centaur", "Spirit"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: creature_card_in_your_graveyard(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
