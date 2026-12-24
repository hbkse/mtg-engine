use crate::ids::SEARCH_THE_PREMISES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Search the Premises: Whenever a creature attacks you or a planeswalker you control, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEARCH_THE_PREMISES, "Search the Premises", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, investigate."),
    )
}
