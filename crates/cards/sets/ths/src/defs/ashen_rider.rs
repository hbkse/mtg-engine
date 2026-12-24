use crate::ids::ASHEN_RIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashen Rider: Flying
// When this creature enters or dies, exile target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHEN_RIDER,
        "Ashen Rider",
        "{4}{W}{W}{B}{B}",
        &["Archon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters or dies, exile target permanent."),
    )
}
