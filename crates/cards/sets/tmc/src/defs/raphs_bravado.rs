use crate::helpers::*;
use crate::ids::RAPHS_BRAVADO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Raph's Bravado: During your turn, attacking creatures get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAPHS_BRAVADO, "Raph's Bravado", "{1}{R}").with_ability(
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::creature().attacking(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ),
    )
}
