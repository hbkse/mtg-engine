use crate::ids::TETHERMAGES_ADVANTAGE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tethermage's Advantage: Target creature gets +2/+2 and gains reach until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TETHERMAGES_ADVANTAGE, "Tethermage's Advantage", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Reach),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
