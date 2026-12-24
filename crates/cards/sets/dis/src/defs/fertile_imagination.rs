use crate::helpers::*;
use crate::ids::FERTILE_IMAGINATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Fertile Imagination: Choose a card type. Target opponent reveals their hand. Create two 1/1 green Saproling creature tokens for each card of the chosen type revealed this way. (Artifact, battle, creature, enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(FERTILE_IMAGINATION, "Fertile Imagination", "{2}{G}{G}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCardType,
            Effect::Reveal(Objects::Matching(their_hand())),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("dis", token_ids::SAPROLING),
                Amount::Scaled(Box::new(count(their_hand().chosen_card_type())), 2),
            ),
        ]),
    )
}
