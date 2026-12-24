use crate::ids::SAMUTS_SPRINT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Samut's Sprint: Target creature gets +2/+1 and gains haste until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAMUTS_SPRINT, "Samut's Sprint", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::scry(1),
        ]),
    )
}
