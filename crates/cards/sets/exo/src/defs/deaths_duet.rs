use crate::helpers::*;
use crate::ids::DEATHS_DUET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Death's Duet: Return two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATHS_DUET, "Death's Duet", "{2}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
