use crate::ids::COLOSSAL_MIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Colossal Might: Target creature gets +4/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLOSSAL_MIGHT, "Colossal Might", "{R}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 4, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
