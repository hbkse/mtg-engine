use crate::ids::LAST_KISS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Last Kiss: Last Kiss deals 2 damage to target creature and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAST_KISS, "Last Kiss", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(2, 0), Effect::gain_life(2)]),
    )
}
