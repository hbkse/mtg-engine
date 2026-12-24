use crate::ids::STEEL_OF_THE_GODHEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Steel of the Godhead: Enchant creature
// As long as enchanted creature is white, it gets +1/+1 and has lifelink. (Damage dealt by the creature also causes its controller to gain that much life.)
// As long as enchanted creature is blue, it gets +1/+1 and can't be blocked.
pub fn card() -> CardDefinition {
    let is = |color: Color| Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature().color(color),
    };
    let boost = || StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    };
    CardDefinition::aura(
        STEEL_OF_THE_GODHEAD,
        "Steel of the Godhead",
        "{2}{W/U}",
        ObjectFilter::creature(),
    )
    // The two halves are separate and cumulative for a white-and-blue
    // creature.
    .with_ability(Ability::as_long_as(is(Color::White), boost()))
    .with_ability(Ability::as_long_as(
        is(Color::White),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
    .with_ability(Ability::as_long_as(is(Color::Blue), boost()))
    .with_ability(Ability::as_long_as(
        is(Color::Blue),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
