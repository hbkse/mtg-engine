use crate::helpers::*;
use crate::ids::IVORY_GUARDIANS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ivory Guardians: Protection from red
// Creatures named Ivory Guardians get +1/+1 as long as an opponent controls a nontoken red permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVORY_GUARDIANS,
        "Ivory Guardians",
        "{4}{W}{W}",
        &["Giant", "Cleric"],
        3,
        3,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(Ability::as_long_as(
        one_exists(
            ObjectFilter::permanent()
                .color(Color::Red)
                .token(false)
                .opponent_controls(),
        ),
        // Every creature with that name, whoever controls it.
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().named("Ivory Guardians"),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
