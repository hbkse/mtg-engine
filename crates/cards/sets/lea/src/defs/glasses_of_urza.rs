use crate::ids::GLASSES_OF_URZA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Glasses of Urza: {T}: Look at target player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLASSES_OF_URZA, "Glasses of Urza", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
        )
        .with_text("{T}: Look at target player's hand."),
    )
}
