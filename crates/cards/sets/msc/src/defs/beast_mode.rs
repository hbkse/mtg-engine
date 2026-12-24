use crate::helpers::*;
use crate::ids::BEAST_MODE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Beast Mode: Teamwork 1 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 1 or more.)
// Target creature gets +2/+2 and gains trample until end of turn. Also put a +1/+1 counter on that creature if this spell was cast using teamwork.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BEAST_MODE, "Beast Mode", "{1}{G}")
        .with_ability(Ability::teamwork(1))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                pump_and_grant(0, 2, 2, Keyword::Trample),
                Effect::when(Condition::CastUsingTeamwork, plus_counter(0)),
            ]),
        )
}
