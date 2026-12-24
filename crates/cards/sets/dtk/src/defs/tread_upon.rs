use crate::ids::TREAD_UPON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tread Upon: Target creature gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TREAD_UPON, "Tread Upon", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
