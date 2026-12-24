use crate::helpers::*;
use crate::ids::RIDDLEKEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Riddlekeeper: Whenever a creature attacks you or a planeswalker you control, that creature's controller mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RIDDLEKEEPER, "Riddlekeeper", "{2}{U}", &["Homunculus"], 1, 4).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::Mill {
                player: PlayerRef::ControllerOf(That::Triggering),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, that creature's controller mills two cards."),
    )
}
