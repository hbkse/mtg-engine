use crate::ids::CIRCLE_OF_PROTECTION_RED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Circle of Protection: Red: {1}: The next time a red source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_PROTECTION_RED, "Circle of Protection: Red", "{1}{W}")
        .with_ability(
            Ability::activated(
                vec![mtg_engine_core::ability::Cost::Mana(mtg_engine_core::mana::ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::prevent_next_from_chosen_source(
                    ObjectFilter::permanent().color(mtg_engine_core::mana::Color::Red),
                    None,
                ),
            )
            .with_text("{1}: The next time a red source of your choice would deal damage to you this turn, prevent that damage."),
        )
}
