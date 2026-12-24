use crate::helpers::*;
use crate::ids::FEED_THE_CAULDRON;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feed the Cauldron: Destroy target creature with mana value 3 or less. If it's your turn, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEED_THE_CAULDRON, "Feed the Cauldron", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value(3),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::YourTurn,
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            ),
        ]),
    )
}
