use crate::helpers::*;
use crate::ids::LETHAL_PROTECTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lethal Protection: Destroy target creature. Return up to one target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LETHAL_PROTECTION, "Lethal Protection", "{3}{B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(creature_card_in_your_graveyard()).optional(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ReturnToHand(Objects::Target(1)),
        ]),
    )
}
