use crate::ids::RUNES_OF_THE_DEUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Runes of the Deus: Enchant creature
// As long as enchanted creature is red, it gets +1/+1 and has double strike. (It deals both first-strike and regular combat damage.)
// As long as enchanted creature is green, it gets +1/+1 and has trample.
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
    let grant = |keyword: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(keyword)),
    };
    CardDefinition::aura(
        RUNES_OF_THE_DEUS,
        "Runes of the Deus",
        "{4}{R/G}",
        ObjectFilter::creature(),
    )
    // Separate and cumulative for a red-and-green creature.
    .with_ability(Ability::as_long_as(is(Color::Red), boost()))
    .with_ability(Ability::as_long_as(
        is(Color::Red),
        grant(Keyword::DoubleStrike),
    ))
    .with_ability(Ability::as_long_as(is(Color::Green), boost()))
    .with_ability(Ability::as_long_as(
        is(Color::Green),
        grant(Keyword::Trample),
    ))
}
