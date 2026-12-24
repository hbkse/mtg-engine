use crate::ids::SUBTERRANEAN_SCHOONER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Subterranean Schooner: Whenever this Vehicle attacks, target creature that crewed it this turn explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard.)
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SUBTERRANEAN_SCHOONER, "Subterranean Schooner", "{1}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                // Rule 702.122c: a creature that crewed it this turn.
                vec![TargetSpec::object(ObjectFilter::creature().crewed_source())],
                Effect::explores(Objects::Target(0)),
            )
            .with_text(
                "Whenever this Vehicle attacks, target creature that crewed it this turn explores.",
            ),
        )
        .with_ability(Ability::crew(1))
}
