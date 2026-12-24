use crate::ids::UNSUBTLE_MOCKERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Unsubtle Mockery: Unsubtle Mockery deals 4 damage to target creature. Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNSUBTLE_MOCKERY, "Unsubtle Mockery", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::damage(4, 0), Effect::surveil(1)]),
    )
}
