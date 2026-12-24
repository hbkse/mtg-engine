use crate::helpers::*;
use crate::ids::AKOUM_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Akoum Hellkite: Flying
// Landfall — Whenever a land you control enters, this creature deals 1 damage to any target. If that land is a Mountain, this creature deals 2 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AKOUM_HELLKITE, "Akoum Hellkite", "{4}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::any_target()],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().subtype("Mountain"),
                    },
                    Effect::damage(2, 0),
                    Effect::damage(1, 0),
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, this creature deals 1 damage to any target. If that land is a Mountain, this creature deals 2 damage instead."),
        )
}
