use crate::ids::STAGGERING_SIZE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Staggering Size: Target creature gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAGGERING_SIZE, "Staggering Size", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
