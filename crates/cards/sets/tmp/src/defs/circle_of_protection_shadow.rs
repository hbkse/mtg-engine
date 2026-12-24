use crate::helpers::*;
use crate::ids::CIRCLE_OF_PROTECTION_SHADOW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Circle of Protection: Shadow: {1}: The next time a creature of your choice with shadow would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        CIRCLE_OF_PROTECTION_SHADOW,
        "Circle of Protection: Shadow",
        "{1}{W}",
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::prevent_next_from_chosen_source(
                ObjectFilter::creature().with_keyword(Keyword::Shadow),
                None,
            ),
        )
        .with_text("{1}: The next time a creature of your choice with shadow would deal damage to you this turn, prevent that damage."),
    )
}
