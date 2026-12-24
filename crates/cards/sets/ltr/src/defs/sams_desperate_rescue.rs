use crate::helpers::*;
use crate::ids::SAMS_DESPERATE_RESCUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sam's Desperate Rescue: Return target creature card from your graveyard to your hand. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAMS_DESPERATE_RESCUE, "Sam's Desperate Rescue", "{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::ring_tempts_you(),
        ]),
    )
}
