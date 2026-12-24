use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 blue Illusion creature token with "This token gets +1/+0 for each
/// other Illusion you control."
pub fn token() -> CardDefinition {
    creature("Illusion", &[Color::Blue], &["Illusion"], 1, 1).with_ability(Ability::Static(
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Illusion")
                        .you_control()
                        .other(),
                ),
                what: Aggregate::Count,
            },
            toughness: Amount::Fixed(0),
        },
    ))
}
