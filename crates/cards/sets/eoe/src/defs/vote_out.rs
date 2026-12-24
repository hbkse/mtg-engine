use crate::ids::VOTE_OUT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vote Out: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOTE_OUT, "Vote Out", "{3}{B}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
