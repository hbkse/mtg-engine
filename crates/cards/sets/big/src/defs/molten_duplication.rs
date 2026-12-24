use crate::helpers::*;
use crate::ids::MOLTEN_DUPLICATION;
use mtg_engine_core::ability::{CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Molten Duplication: Create a token that's a copy of target artifact or creature you control, except it's an artifact in addition to its other types. It gains haste until end of turn. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_DUPLICATION, "Molten Duplication", "{1}{R}").spell(
        vec![TargetSpec::object(artifact_or_creature().you_control())],
        Effect::seq(vec![
            token_copy(
                Objects::Target(0),
                CopyExceptions {
                    add_types: vec![CardType::Artifact],
                    ..Default::default()
                },
            )
            .named("created"),
            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ]),
    )
}
