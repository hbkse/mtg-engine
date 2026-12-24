use crate::ids::SOUL_SCAR_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// If a source you control would deal noncombat damage to a creature an opponent controls, put that many -1/-1 counters on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_SCAR_MAGE,
        "Soul-Scar Mage",
        "{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(Ability::prowess())
    // Rule 614.1a: the damage isn't dealt; "that many" is the
    // damage.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: true,
            combat: Some(false),
            to: Some(ObjectFilter::creature()),
            to_player: None,
        },
        instead: Instead::Effect(Box::new(Effect::PutCounters {
            on: Objects::Triggering,
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::EventAmount,
        })),
    }))
}
