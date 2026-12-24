use crate::ids::KING_SULEIMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// King Suleiman: {T}: Destroy target Djinn or Efreet.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KING_SULEIMAN,
        "King Suleiman",
        "{1}{W}",
        &["Human", "Noble"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().with(
                Predicate::Subtype(vec!["Djinn".into(), "Efreet".into()]),
            ))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target Djinn or Efreet."),
    )
}
