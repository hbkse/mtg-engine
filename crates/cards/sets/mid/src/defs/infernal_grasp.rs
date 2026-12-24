use crate::ids::INFERNAL_GRASP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Infernal Grasp: Destroy target creature. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INFERNAL_GRASP, "Infernal Grasp", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
