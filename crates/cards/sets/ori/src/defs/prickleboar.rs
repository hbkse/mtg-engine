use crate::ids::PRICKLEBOAR;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Prickleboar: During your turn, this creature gets +2/+0 and has first strike. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRICKLEBOAR, "Prickleboar", "{4}{R}", &["Boar"], 3, 3)
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(FirstStrike)),
            },
        ))
}
