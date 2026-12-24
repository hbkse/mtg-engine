use crate::helpers::*;
use crate::ids::ATOMIZE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Atomize: Destroy target nonland permanent. Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ATOMIZE, "Atomize", "{2}{B}{G}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::Proliferate,
        ]),
    )
}
