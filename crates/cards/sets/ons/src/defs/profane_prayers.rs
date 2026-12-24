use crate::helpers::*;
use crate::ids::PROFANE_PRAYERS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Profane Prayers: Profane Prayers deals X damage to any target and you gain X life, where X is the number of Clerics on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PROFANE_PRAYERS, "Profane Prayers", "{2}{B}{B}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: number_of("Cleric"),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: number_of("Cleric"),
            },
        ]),
    )
}
