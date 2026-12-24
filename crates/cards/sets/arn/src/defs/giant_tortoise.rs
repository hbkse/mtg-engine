use crate::helpers::*;
use crate::ids::GIANT_TORTOISE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Giant Tortoise: This creature gets +0/+3 as long as it's untapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_TORTOISE,
        "Giant Tortoise",
        "{1}{U}",
        &["Turtle"],
        1,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(3),
        },
    ))
}
