use crate::helpers::*;
use crate::ids::MARCH_OF_THE_RETURNED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// March of the Returned: Return up to two target creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARCH_OF_THE_RETURNED, "March of the Returned", "{3}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
