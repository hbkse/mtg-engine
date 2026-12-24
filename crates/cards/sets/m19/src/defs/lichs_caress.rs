use crate::ids::LICHS_CARESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lich's Caress: Destroy target creature. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LICHS_CARESS, "Lich's Caress", "{3}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
