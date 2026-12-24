use crate::helpers::*;
use crate::ids::CIRCLE_OF_PROTECTION_GREEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Circle of Protection: Green: {1}: The next time a green source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_PROTECTION_GREEN, "Circle of Protection: Green", "{1}{W}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::prevent_next_from_chosen_source(ObjectFilter::permanent().color(Color::Green), None),
            )
            .with_text("{1}: The next time a green source of your choice would deal damage to you this turn, prevent that damage."),
        )
}
