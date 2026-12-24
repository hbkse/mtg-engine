use crate::ids::MASSIVE_MIGHT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Massive Might: Target creature gets +2/+2 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MASSIVE_MIGHT, "Massive Might", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
