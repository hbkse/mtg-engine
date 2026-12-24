use crate::helpers::*;
use crate::ids::PINECONE_STRIKE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pinecone Strike: Choose one or both —
// • Pinecone Strike deals 3 damage to target creature. If that creature would die this turn, exile it instead.
// • Destroy target artifact token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PINECONE_STRIKE, "Pinecone Strike", "{1}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![Effect::damage(3, 0), exile_instead_of_dying(0)]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .token(true),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
