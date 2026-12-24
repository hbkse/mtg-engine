use crate::ids::MISHRAS_DOMINATION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mishra's Domination: Enchant creature
// As long as you control enchanted creature, it gets +2/+2. Otherwise, it can't block.
pub fn card() -> CardDefinition {
    let you_control_it = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::permanent().you_control(),
    };
    CardDefinition::aura(
        MISHRAS_DOMINATION,
        "Mishra's Domination",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(
        you_control_it(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_it())),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlock,
        },
    ))
}
