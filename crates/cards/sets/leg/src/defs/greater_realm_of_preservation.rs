use crate::helpers::*;
use crate::ids::GREATER_REALM_OF_PRESERVATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Greater Realm of Preservation: {1}{W}: The next time a black or red source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        GREATER_REALM_OF_PRESERVATION,
        "Greater Realm of Preservation",
        "{1}{W}",
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            // Rule 615.7: a one-shot shield against the chosen source.
            Effect::prevent_next_from_chosen_source(
                ObjectFilter::permanent().color(Color::Black).color(Color::Red),
                None,
            ),
        )
        .with_text("{1}{W}: The next time a black or red source of your choice would deal damage to you this turn, prevent that damage."),
    )
}
