use crate::ids::FOUL_PLAY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Foul Play: Destroy target creature with power 2 or less. Investigate.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOUL_PLAY, "Foul Play", "{1}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::investigate(),
        ]),
    )
}
