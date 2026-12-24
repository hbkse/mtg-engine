use crate::ids::ARACHNOID_ADAPTATION;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arachnoid Adaptation: Target creature gets +2/+2 and gains reach until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARACHNOID_ADAPTATION, "Arachnoid Adaptation", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Reach),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
