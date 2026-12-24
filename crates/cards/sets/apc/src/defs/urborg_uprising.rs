use crate::helpers::*;
use crate::ids::URBORG_UPRISING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Urborg Uprising: Return up to two target creature cards from your graveyard to your hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(URBORG_UPRISING, "Urborg Uprising", "{4}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::draw(1),
        ]),
    )
}
