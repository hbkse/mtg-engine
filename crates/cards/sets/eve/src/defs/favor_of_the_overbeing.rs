use crate::ids::FAVOR_OF_THE_OVERBEING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Favor of the Overbeing: Enchant creature
// As long as enchanted creature is green, it gets +1/+1 and has vigilance.
// As long as enchanted creature is blue, it gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    let is = |color: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::in_zone(FilterZone::Any).color(color),
    };
    let pump = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    CardDefinition::aura(
        FAVOR_OF_THE_OVERBEING,
        "Favor of the Overbeing",
        "{1}{G/U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(is(Color::Green), pump()))
    .with_ability(Ability::as_long_as(
        is(Color::Green),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
    .with_ability(Ability::as_long_as(is(Color::Blue), pump()))
    .with_ability(Ability::as_long_as(
        is(Color::Blue),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
