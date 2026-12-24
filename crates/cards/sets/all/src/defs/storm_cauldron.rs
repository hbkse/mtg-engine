use crate::ids::STORM_CAULDRON;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Storm Cauldron: Each player may play an additional land during each of their turns.
// Whenever a land is tapped for mana, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STORM_CAULDRON, "Storm Cauldron", "{5}")
        // Rules 305.2 / 305.2a.
        .with_ability(Ability::Static(StaticAbility::PlayersPlayAdditionalLand {
            who: Who::Any,
        }))
        .with_ability(
            // Rules 106.12a / 605.1b: it adds no mana, so it uses the
            // stack.
            Ability::triggered(
                Trigger::TappedForMana(ObjectFilter::permanent().with_type(CardType::Land)),
                vec![],
                Effect::ReturnToHand(Objects::Triggering),
            )
            .with_text("Whenever a land is tapped for mana, return it to its owner's hand."),
        )
}
