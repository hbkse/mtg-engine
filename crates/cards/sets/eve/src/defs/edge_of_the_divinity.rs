use crate::ids::EDGE_OF_THE_DIVINITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Edge of the Divinity: Enchant creature
// As long as enchanted creature is white, it gets +1/+2.
// As long as enchanted creature is black, it gets +2/+1.
pub fn card() -> CardDefinition {
    let is = |color: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::in_zone(FilterZone::Any).color(color),
    };
    CardDefinition::aura(
        EDGE_OF_THE_DIVINITY,
        "Edge of the Divinity",
        "{W/B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(
        is(Color::White),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::as_long_as(
        is(Color::Black),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
}
