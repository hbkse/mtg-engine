use crate::ids::DRAMATIC_RESCUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dramatic Rescue: Return target creature to its owner's hand. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAMATIC_RESCUE, "Dramatic Rescue", "{W}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
