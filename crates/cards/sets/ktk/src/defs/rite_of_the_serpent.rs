use crate::helpers::*;
use crate::ids::RITE_OF_THE_SERPENT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rite of the Serpent: Destroy target creature. If that creature had a +1/+1 counter on it, create a 1/1 green Snake creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITE_OF_THE_SERPENT, "Rite of the Serpent", "{4}{B}{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 608.2h: whether it had a counter is judged before it is destroyed.
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne),
            },
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::create_tokens(token("ktk", token_ids::SNAKE_1_1_GREEN), 1),
            ]),
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
