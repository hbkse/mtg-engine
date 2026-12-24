use crate::helpers::*;
use crate::ids::MAESTROS_ASCENDANCY;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Maestros Ascendancy: Once during each of your turns, you may cast an instant or sorcery spell from your graveyard by sacrificing a creature in addition to paying its other costs. If a spell cast this way would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAESTROS_ASCENDANCY, "Maestros Ascendancy", "{U}{B}{R}")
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
            additional_costs: vec![Cost::SacrificeMatching(creatures_you_control())],
            life_for_mana_value: false,
        }))
}
