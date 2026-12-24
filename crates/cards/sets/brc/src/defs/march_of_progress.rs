use crate::helpers::*;
use crate::ids::MARCH_OF_PROGRESS;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{Predicate, TargetSpec};

// March of Progress: Choose target artifact creature you control. For each creature chosen this way, create a token that's a copy of it.
// Overload {6}{U} (You may cast this spell for its overload cost. If you do, change its text by replacing all instances of "target" with "each.")
pub fn card() -> CardDefinition {
    let artifact_creature =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::sorcery(MARCH_OF_PROGRESS, "March of Progress", "{2}{U}")
        .spell(
            vec![TargetSpec::object(artifact_creature())],
            token_copy(Objects::Target(0), CopyExceptions::default()),
        )
        .with_overload(
            "{6}{U}",
            token_copy(
                Objects::Matching(artifact_creature()),
                CopyExceptions::default(),
            ),
        )
}
