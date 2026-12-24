use crate::ids::TAHNGARTHS_RAGE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tahngarth's Rage: Enchant creature
// Enchanted creature gets +3/+0 as long as it's attacking. Otherwise, it gets -2/-1.
pub fn card() -> CardDefinition {
    let attacking = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().attacking(),
    };
    CardDefinition::aura(
        TAHNGARTHS_RAGE,
        "Tahngarth's Rage",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(
        attacking(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(attacking())),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(-1),
        },
    ))
}
