use crate::ids::PHYTOHYDRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Phytohydra: If damage would be dealt to this creature, put that many +1/+1 counters on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYTOHYDRA,
        "Phytohydra",
        "{2}{G}{W}{W}",
        &["Plant", "Hydra"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any),
            opponents_only: false,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
        },
        instead: Instead::Effect(Box::new(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::EventAmount,
        })),
    }))
}
