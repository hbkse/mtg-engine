use crate::ids::THOUGHT_REFLECTION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Thought Reflection: If you would draw a card, draw two cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOUGHT_REFLECTION, "Thought Reflection", "{4}{U}{U}{U}")
        // Rule 614.11: a replacement of a draw.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Double,
        }))
}
