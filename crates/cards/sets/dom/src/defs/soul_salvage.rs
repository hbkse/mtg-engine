use crate::helpers::*;
use crate::ids::SOUL_SALVAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Soul Salvage: Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_SALVAGE, "Soul Salvage", "{2}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
