use crate::helpers::*;
use crate::ids::SPECTACULAR_TACTICS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spectacular Tactics: Choose one —
// • Put a +1/+1 counter on target creature you control. It gains hexproof until end of turn.
// • Destroy target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPECTACULAR_TACTICS, "Spectacular Tactics", "{1}{W}").modal(vec![
        (
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            ]),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
