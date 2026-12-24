use crate::helpers::*;
use crate::ids::BARRELING_ATTACK;
use mtg_engine_core::ability::{Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barreling Attack: Target creature gains trample until end of turn. When that creature becomes blocked this turn, it gets +1/+1 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    let blockers = || {
        count(ObjectFilter::creature().blocking(ObjectFilter::creature().among(Objects::Target(0))))
    };
    CardDefinition::instant(BARRELING_ATTACK, "Barreling Attack", "{2}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::Delayed {
                at: DelayedAt::NextTime(Box::new(Trigger::BecomesBlocked {
                    what: ObjectFilter::creature().among(Objects::Target(0)),
                    each_creature: false,
                    by: None,
                })),
                effect: Box::new(Effect::Pump {
                    what: Objects::Target(0),
                    power: blockers(),
                    toughness: blockers(),
                }),
                targets: vec![],
                this_turn: true,
            },
        ]),
    )
}
