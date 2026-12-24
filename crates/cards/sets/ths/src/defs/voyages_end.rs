use crate::ids::VOYAGES_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Voyage's End: Return target creature to its owner's hand. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOYAGES_END, "Voyage's End", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::scry(1),
        ]),
    )
}
