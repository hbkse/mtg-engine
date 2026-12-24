use crate::helpers::*;
use crate::ids::TORTURED_EXISTENCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tortured Existence: {B}, Discard a creature card: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TORTURED_EXISTENCE, "Tortured Existence", "{B}").with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
            ],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{B}, Discard a creature card: Return target creature card from your graveyard to your hand."),
    )
}
