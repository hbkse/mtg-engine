use crate::helpers::*;
use crate::ids::THE_ART_OF_TEA;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Art of Tea: Put a +1/+1 counter on up to one target creature you control. Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(THE_ART_OF_TEA, "The Art of Tea", "{1}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(creatures_you_control()).optional()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::create_tokens(token("tla", token_ids::FOOD), 1),
            ]),
        )
}
