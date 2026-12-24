use crate::helpers::*;
use crate::ids::DEADLY_WANDERINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Deadly Wanderings: As long as you control exactly one creature, that creature gets +2/+0 and has deathtouch and lifelink.
pub fn card() -> CardDefinition {
    let exactly_one = || Condition::AmountEquals {
        amount: count(creatures_you_control()),
        n: 1,
    };
    CardDefinition::enchantment(DEADLY_WANDERINGS, "Deadly Wanderings", "{3}{B}{B}")
        .with_ability(Ability::as_long_as(
            exactly_one(),
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            exactly_one(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
            },
        ))
        .with_ability(Ability::as_long_as(
            exactly_one(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
            },
        ))
}
