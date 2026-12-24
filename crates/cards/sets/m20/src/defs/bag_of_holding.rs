use crate::helpers::*;
use crate::ids::BAG_OF_HOLDING;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bag of Holding: Whenever you discard a card, exile that card from your graveyard.
// {2}, {T}: Draw a card, then discard a card.
// {4}, {T}, Sacrifice this artifact: Return all cards exiled with this artifact to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BAG_OF_HOLDING, "Bag of Holding", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::You),
                vec![],
                // Only if it's still in the graveyard (rule 400.7). Rule
                // 607.2a: linked to the last ability.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Graveyard),
                    },
                    Effect::ExileWithSource(Objects::Triggering),
                ),
            )
            .with_text("Whenever you discard a card, exile that card from your graveyard."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], loot())
                .with_text("{2}, {T}: Draw a card, then discard a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("{4}, {T}, Sacrifice this artifact: Return all cards exiled with this artifact to their owner's hand."),
        )
}
