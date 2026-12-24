use crate::helpers::*;
use crate::ids::FATED_INFATUATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fated Infatuation: Create a token that's a copy of target creature you control. If it's your turn, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATED_INFATUATION, "Fated Infatuation", "{U}{U}{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            token_copy(Objects::Target(0), CopyExceptions::default()),
            Effect::when(Condition::YourTurn, Effect::scry(2)),
        ]),
    )
}
