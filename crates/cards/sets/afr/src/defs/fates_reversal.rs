use crate::helpers::*;
use crate::ids::FATES_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fates' Reversal: Return up to one target creature card from your graveyard to your hand. Venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATES_REVERSAL, "Fates' Reversal", "{1}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard()).optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::venture(),
        ]),
    )
}
