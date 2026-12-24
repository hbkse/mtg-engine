use crate::helpers::*;
use crate::ids::TAINTED_TREATS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tainted Treats: Destroy target artifact or creature. If its mana value was 4 or less, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAINTED_TREATS, "Tainted Treats", "{1}{B}{G}").spell(
        vec![TargetSpec::object(artifact_or_creature())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: its mana value as it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: artifact_or_creature().max_mana_value(4),
                },
                Effect::create_tokens(token("tmt", token_ids::FOOD), 1),
            ),
        ]),
    )
}
