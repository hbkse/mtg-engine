use crate::helpers::*;
use crate::ids::KESS_DISSIDENT_MAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Kess, Dissident Mage: Flying
// Once during each of your turns, you may cast an instant or sorcery spell from your graveyard. If a spell cast this way would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KESS_DISSIDENT_MAGE,
        "Kess, Dissident Mage",
        "{1}{U}{B}{R}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: true,
        filter: instant_or_sorcery_in_your_graveyard(),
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
