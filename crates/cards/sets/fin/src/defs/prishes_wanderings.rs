use crate::helpers::put_counters;
use crate::ids::PRISHES_WANDERINGS;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Prishe's Wanderings: Search your library for a basic land card or Town card, put it onto the battlefield tapped, then shuffle. When you search your library this way, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::instant(PRISHES_WANDERINGS, "Prishe's Wanderings", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    any().with_type(CardType::Land).supertype(Supertype::Basic),
                    any().subtype("Town"),
                ]),
                1,
                CardDestination::BattlefieldTapped,
            ),
            // Rule 603.12: the search happened, so it triggers.
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature().you_control()],
                effect: Box::new(put_counters(
                    Objects::Target(0),
                    CounterKind::PlusOnePlusOne,
                    1,
                )),
            },
        ]),
    )
}
