use crate::ids::CLEAR_A_PATH;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clear a Path: Destroy target creature with defender.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEAR_A_PATH, "Clear a Path", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_keyword(Keyword::Defender),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
