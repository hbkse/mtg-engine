use crate::helpers::*;
use crate::ids::RESOURCEFUL_RETURN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Resourceful Return: Return target creature card from your graveyard to your hand. If you control an artifact, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESOURCEFUL_RETURN, "Resourceful Return", "{1}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(
                control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
                Effect::draw(1),
            ),
        ]),
    )
}
