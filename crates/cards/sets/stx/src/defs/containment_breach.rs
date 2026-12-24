use crate::helpers::*;
use crate::ids::CONTAINMENT_BREACH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Containment Breach: Destroy target artifact or enchantment. If its mana value is 2 or less, create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONTAINMENT_BREACH, "Containment Breach", "{2}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: its mana value as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
                    },
                    Effect::create_tokens(
                        token(
                            "stx",
                            token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                        ),
                        1,
                    ),
                ),
            ]),
        )
}
