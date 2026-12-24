use crate::helpers::*;
use crate::ids::SPIRIT_OF_RESISTANCE;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Spirit of Resistance: As long as you control a permanent of each color, prevent all damage that would be dealt to you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRIT_OF_RESISTANCE, "Spirit of Resistance", "{2}{W}")
        .with_ability(Ability::as_long_as(
            Condition::All(
                Color::ALL
                    .into_iter()
                    .map(|color| you_control_one(ObjectFilter::permanent().color(color)))
                    .collect(),
            ),
            StaticAbility::Prevent {
                combat: None,
                to: None,
                to_player: Some(Who::You),
                from: None,
                amount: PreventionAmount::All,
                then: None,
            },
        ))
}
