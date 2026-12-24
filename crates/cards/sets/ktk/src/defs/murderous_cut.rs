use crate::ids::MURDEROUS_CUT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Murderous Cut: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MURDEROUS_CUT, "Murderous Cut", "{4}{B}")
        .with_keywords(&[Delve])
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
