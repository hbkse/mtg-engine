use crate::helpers::*;
use crate::ids::REDUCE_TO_MEMORY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Reduce to Memory: Exile target nonland permanent. Its controller creates a 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REDUCE_TO_MEMORY, "Reduce to Memory", "{1}{W}{W}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("stx", token_ids::SPIRIT_3_2_WHITE_RED),
                    Amount::Fixed(1),
                ),
            ]),
        )
}
