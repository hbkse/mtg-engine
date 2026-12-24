use crate::helpers::*;
use crate::ids::HOW_TO_START_A_RIOT;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// How to Start a Riot: Target creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)
// Creatures target player controls get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOW_TO_START_A_RIOT, "How to Start a Riot", "{2}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature(), TargetSpec::player()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Menace),
                pump_all(
                    ObjectFilter::creature().controlled_by_target(1),
                    Amount::Fixed(2),
                ),
            ]),
        )
}
