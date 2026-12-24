use crate::ids::ACROBATIC_LEAP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Acrobatic Leap: Target creature gets +1/+3 and gains flying until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACROBATIC_LEAP, "Acrobatic Leap", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
