use crate::helpers::*;
use crate::ids::HOMICIDAL_SECLUSION;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Homicidal Seclusion: As long as you control exactly one creature, that creature gets +3/+1 and has lifelink.
pub fn card() -> CardDefinition {
    let one = || Condition::AmountEquals {
        amount: count(creatures_you_control()),
        n: 1,
    };
    CardDefinition::enchantment(HOMICIDAL_SECLUSION, "Homicidal Seclusion", "{4}{B}")
        .with_ability(Ability::as_long_as(
            one(),
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(Ability::as_long_as(
            one(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
            },
        ))
}
