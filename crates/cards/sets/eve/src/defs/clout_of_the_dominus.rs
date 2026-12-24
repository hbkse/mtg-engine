use crate::ids::CLOUT_OF_THE_DOMINUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Clout of the Dominus: Enchant creature
// As long as enchanted creature is blue, it gets +1/+1 and has shroud. (It can't be the target of spells or abilities.)
// As long as enchanted creature is red, it gets +1/+1 and has haste.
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
    let grant = |keyword: Keyword| StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(keyword)),
    };
    CardDefinition::aura(
        CLOUT_OF_THE_DOMINUS,
        "Clout of the Dominus",
        "{U/R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(is(Color::Blue), pump()))
    .with_ability(Ability::as_long_as(is(Color::Blue), grant(Keyword::Shroud)))
    .with_ability(Ability::as_long_as(is(Color::Red), pump()))
    .with_ability(Ability::as_long_as(is(Color::Red), grant(Keyword::Haste)))
}
