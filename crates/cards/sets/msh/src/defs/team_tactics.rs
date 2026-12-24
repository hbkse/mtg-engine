use crate::ids::TEAM_TACTICS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Team Tactics: Teamwork 1 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 1 or more.)
// Target creature gains double strike until end of turn. If this spell was cast using teamwork, that creature also gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEAM_TACTICS, "Team Tactics", "{1}{R}")
        .with_ability(Ability::teamwork(1))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), DoubleStrike),
                Effect::when(
                    Condition::CastUsingTeamwork,
                    Effect::gain_keyword(Objects::Target(0), Trample),
                ),
            ]),
        )
}
