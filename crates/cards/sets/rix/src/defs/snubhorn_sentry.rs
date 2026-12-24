use crate::ids::SNUBHORN_SENTRY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Snubhorn Sentry: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// This creature gets +3/+0 as long as you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNUBHORN_SENTRY,
        "Snubhorn Sentry",
        "{W}",
        &["Dinosaur"],
        0,
        3,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
