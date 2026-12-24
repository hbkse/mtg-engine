use crate::helpers::*;
use crate::ids::GLEEFUL_DEMOLITION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gleeful Demolition: Destroy target artifact. If you controlled that artifact, create three 1/1 red Phyrexian Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLEEFUL_DEMOLITION, "Gleeful Demolition", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // "Controlled": as it last existed (rule 608.2h).
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().you_control(),
                },
                Effect::create_tokens(token("one", token_ids::PHYREXIAN_GOBLIN), 3),
            ),
        ]),
    )
}
