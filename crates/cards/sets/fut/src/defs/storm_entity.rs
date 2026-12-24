use crate::ids::STORM_ENTITY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Storm Entity: Haste
// This creature enters with a +1/+1 counter on it for each other spell cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORM_ENTITY, "Storm Entity", "{1}{R}", &["Elemental"], 1, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            // Rule 614.1c: every other spell cast this turn by any player,
            // including ones cast while it was on the stack.
            count: Amount::count_this_turn(EventFilter::cast(
                Who::Any,
                ObjectFilter::spell().other(),
            )),
            condition: None,
        }))
}
