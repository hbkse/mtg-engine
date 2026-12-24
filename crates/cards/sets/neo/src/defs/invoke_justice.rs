use crate::helpers::*;
use crate::ids::INVOKE_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Invoke Justice: Return target permanent card from your graveyard to the battlefield, then distribute four +1/+1 counters among any number of creatures and/or Vehicles target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVOKE_JUSTICE, "Invoke Justice", "{1}{W}{W}{W}{W}").spell(
        vec![
            TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control()),
            TargetSpec::player(),
        ],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::DistributeCounters {
                among: creature_or_vehicle().controlled_by_target(1),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(4),
            },
        ]),
    )
}
