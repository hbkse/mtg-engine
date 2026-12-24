use crate::ids::MULDROTHA_THE_GRAVETIDE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Muldrotha, the Gravetide: During each of your turns, you may play a land and cast a permanent spell of each permanent type from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MULDROTHA_THE_GRAVETIDE,
        "Muldrotha, the Gravetide",
        "{3}{B}{G}{U}",
        &["Elemental", "Avatar"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .any_type(&CardType::PERMANENT_TYPES),
        cast_only: false,
        free: false,
        once_per_type: true,
        condition: Some(Condition::YourTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
