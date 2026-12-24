use crate::helpers::*;
use crate::ids::STORY_CIRCLE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Story Circle: As this enchantment enters, choose a color.
// {W}: The next time a source of your choice of the chosen color would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STORY_CIRCLE, "Story Circle", "{1}{W}{W}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::prevent_next_from_chosen_source(
                    ObjectFilter::permanent().chosen_color(),
                    None,
                ),
            )
            .with_text("{W}: The next time a source of your choice of the chosen color would deal damage to you this turn, prevent that damage."),
        )
}
