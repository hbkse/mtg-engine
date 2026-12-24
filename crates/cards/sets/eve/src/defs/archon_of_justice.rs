use crate::ids::ARCHON_OF_JUSTICE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Archon of Justice: Flying
// When this creature dies, exile target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_JUSTICE,
        "Archon of Justice",
        "{3}{W}{W}",
        &["Archon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::permanent()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature dies, exile target permanent."),
    )
}
