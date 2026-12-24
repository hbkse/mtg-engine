use crate::helpers::*;
use crate::ids::STREET_RIOT;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Street Riot: During your turn, creatures you control get +1/+0 and have trample.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STREET_RIOT, "Street Riot", "{4}{R}")
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Trample)),
            },
        ))
}
