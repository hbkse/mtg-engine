use crate::helpers::*;
use crate::ids::SAHEELIS_ARTISTRY;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saheeli's Artistry: Choose one or both —
// • Create a token that's a copy of target artifact.
// • Create a token that's a copy of target creature, except it's an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAHEELIS_ARTISTRY, "Saheeli's Artistry", "{4}{U}{U}")
        // Rule 700.2d: "choose one or both".
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    token_copy(Objects::Target(0), CopyExceptions::default()),
                ),
                (
                    vec![TargetSpec::creature()],
                    token_copy(
                        Objects::Target(0),
                        CopyExceptions {
                            add_types: vec![CardType::Artifact],
                            ..Default::default()
                        },
                    ),
                ),
            ],
        )
        .choosing_at_least(1)
}
