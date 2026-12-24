use crate::helpers::*;
use crate::ids::MINOTAUR_EXPLORER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Minotaur Explorer: When this creature enters, sacrifice it unless you discard a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_EXPLORER,
        "Minotaur Explorer",
        "{1}{R}",
        &["Minotaur", "Scout"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            unless_paid(
                PlayerRef::Controller,
                ResolutionCost::DiscardAtRandom { count: 1 },
                Effect::sacrifice(Objects::This),
            ),
        )
        .with_text("When this creature enters, sacrifice it unless you discard a card at random."),
    )
}
