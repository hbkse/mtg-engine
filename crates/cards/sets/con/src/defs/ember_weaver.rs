use crate::helpers::*;
use crate::ids::EMBER_WEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ember Weaver: Reach (This creature can block creatures with flying.)
// As long as you control a red permanent, this creature gets +1/+0 and has first strike.
pub fn card() -> CardDefinition {
    let red = || you_control_one(ObjectFilter::permanent().color(Color::Red));
    CardDefinition::creature(EMBER_WEAVER, "Ember Weaver", "{2}{G}", &["Spider"], 2, 3)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::as_long_as(
            red(),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            red(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
}
