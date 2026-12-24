use crate::helpers::*;
use crate::ids::FURNACE_DRAGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Furnace Dragon: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// When this creature enters, if you cast it from your hand, exile all artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_DRAGON,
        "Furnace Dragon",
        "{6}{R}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Affinity(artifact()))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![],
            Effect::exile(Objects::Matching(artifact())),
        )
        .with_text(
            "When this creature enters, if you cast it from your hand, exile all artifacts.",
        ),
    )
}
