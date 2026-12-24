use crate::helpers::*;
use crate::ids::WARG_TACTICS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warg Tactics: Choose one —
// • Destroy target creature with flying.
// • Put a +1/+1 counter on target creature you control. It gains trample and hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WARG_TACTICS, "Warg Tactics", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Trample),
                Effect::gain_keyword(Objects::Target(0), Hexproof),
            ]),
        ),
    ])
}
