use crate::ids::SPREAD_THE_SICKNESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spread the Sickness: Destroy target creature, then proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPREAD_THE_SICKNESS, "Spread the Sickness", "{4}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Proliferate,
        ]),
    )
}
