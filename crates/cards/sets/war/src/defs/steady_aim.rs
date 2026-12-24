use crate::ids::STEADY_AIM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Steady Aim: Untap target creature. It gets +1/+4 and gains reach until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEADY_AIM, "Steady Aim", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 1, 4),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
        ]),
    )
}
