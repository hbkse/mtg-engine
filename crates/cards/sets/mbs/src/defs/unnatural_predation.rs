use crate::ids::UNNATURAL_PREDATION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unnatural Predation: Target creature gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNNATURAL_PREDATION, "Unnatural Predation", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
