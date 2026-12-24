use crate::ids::LURKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Lurker: This creature can't be the target of spells unless it attacked or blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LURKER, "Lurker", "{2}{G}", &["Beast"], 2, 3).with_ability(
        Ability::as_long_as(
            Condition::Not(Box::new(Condition::Any(vec![
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
                ),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::Blocks).object(ObjectFilter::attached_self()),
                ),
            ]))),
            StaticAbility::CantBeTargeted {
                filter: ObjectFilter::attached_self(),
                spells: Some(ObjectFilter::spell()),
                abilities: None,
            },
        ),
    )
}
