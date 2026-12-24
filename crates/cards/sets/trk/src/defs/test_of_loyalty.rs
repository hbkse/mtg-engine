use crate::ids::TEST_OF_LOYALTY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Test of Loyalty: Choose one —
// • Plain, Simple Garak — Exile target card from a graveyard. Draw a card.
// • Of the Obsidian Order — Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEST_OF_LOYALTY, "Test of Loyalty", "{B}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![Effect::exile(Objects::Target(0)), Effect::draw(1)]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
