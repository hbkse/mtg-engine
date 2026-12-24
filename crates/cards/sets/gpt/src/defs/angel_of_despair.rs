use crate::ids::ANGEL_OF_DESPAIR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angel of Despair: Flying
// When this creature enters, destroy target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_DESPAIR,
        "Angel of Despair",
        "{3}{W}{W}{B}{B}",
        &["Angel"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target permanent."),
    )
}
