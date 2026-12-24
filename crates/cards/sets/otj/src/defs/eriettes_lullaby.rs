use crate::ids::ERIETTES_LULLABY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eriette's Lullaby: Destroy target tapped creature. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ERIETTES_LULLABY, "Eriette's Lullaby", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(2),
        ]),
    )
}
