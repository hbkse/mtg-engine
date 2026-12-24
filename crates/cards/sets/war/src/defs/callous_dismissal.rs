use crate::helpers::*;
use crate::ids::CALLOUS_DISMISSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Callous Dismissal: Return target nonland permanent to its owner's hand.
// Amass Zombies 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALLOUS_DISMISSAL, "Callous Dismissal", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::amass_you("Zombie", 1),
        ]),
    )
}
