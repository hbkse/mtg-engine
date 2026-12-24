use crate::ids::SWIFT_JUSTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Swift Justice: Until end of turn, target creature gets +1/+0 and gains first strike and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWIFT_JUSTICE, "Swift Justice", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        ]),
    )
}
