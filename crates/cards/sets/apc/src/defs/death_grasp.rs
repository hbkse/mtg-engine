use crate::ids::DEATH_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Death Grasp: Death Grasp deals X damage to any target. You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEATH_GRASP, "Death Grasp", "{X}{W}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
