use crate::helpers::*;
use crate::ids::CERTAIN_DEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Certain Death: Destroy target creature. Its controller loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CERTAIN_DEATH, "Certain Death", "{5}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(2, PlayerRef::ControllerOfTarget(0)),
            Effect::gain_life(2),
        ]),
    )
}
