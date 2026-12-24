use crate::helpers::*;
use crate::ids::MARCHESAS_DECREE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Marchesa's Decree: When this enchantment enters, you become the monarch.
// Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARCHESAS_DECREE, "Marchesa's Decree", "{3}{B}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
                vec![],
                lose(1, PlayerRef::ControllerOf(That::Triggering)),
            )
            .with_text("Whenever a creature attacks you or a planeswalker you control, that creature's controller loses 1 life."),
        )
}
