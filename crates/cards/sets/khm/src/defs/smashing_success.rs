use crate::helpers::*;
use crate::ids::SMASHING_SUCCESS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Smashing Success: Destroy target artifact or land. If an artifact is destroyed this way, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMASHING_SUCCESS, "Smashing Success", "{3}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)).named("destroyed"),
            // Rule 701.8a: only if it was destroyed, judged as it last
            // existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::named("destroyed"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                },
                Effect::create_tokens(token("khm", token_ids::TREASURE), 1),
            ),
        ]),
    )
}
