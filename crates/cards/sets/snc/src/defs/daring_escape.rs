use crate::ids::DARING_ESCAPE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Daring Escape: Target creature gets +1/+0 and gains first strike until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARING_ESCAPE, "Daring Escape", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            Effect::scry(1),
        ]),
    )
}
