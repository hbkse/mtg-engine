use crate::helpers::*;
use crate::ids::OVERWHELMING_VICTORY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Overwhelming Victory: Overwhelming Victory deals 5 damage to target creature. Each creature you control gains trample and gets +X/+0 until end of turn, where X is the amount of excess damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(OVERWHELMING_VICTORY, "Overwhelming Victory", "{4}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(5, 0).named("damaged"),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
                pump_all(creatures_you_control(), Amount::excess_named("damaged")),
            ]),
        )
}
