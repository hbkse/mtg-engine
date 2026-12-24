use crate::ids::KIORAS_FOLLOWER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kiora's Follower: {T}: Untap another target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIORAS_FOLLOWER,
        "Kiora's Follower",
        "{G}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent."),
    )
}
