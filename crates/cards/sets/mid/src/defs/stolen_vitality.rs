use crate::ids::STOLEN_VITALITY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stolen Vitality: Target creature gets +3/+1 until end of turn. If it's your turn, that creature gains trample until end of turn. Otherwise, it gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STOLEN_VITALITY, "Stolen Vitality", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 1),
            Effect::if_else(
                Condition::YourTurn,
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ),
        ]),
    )
}
