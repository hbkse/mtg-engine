use crate::helpers::*;
use crate::ids::HAZELS_NOCTURNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hazel's Nocturne: Return up to two target creature cards from your graveyard to your hand. Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAZELS_NOCTURNE, "Hazel's Nocturne", "{3}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![Effect::ReturnToHand(Objects::EachTarget), drain(2)]),
    )
}
