use crate::ids::MOGG_CONSCRIPTS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Mogg Conscripts: This creature can't attack unless you've cast a creature spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_CONSCRIPTS, "Mogg Conscripts", "{R}", &["Goblin"], 2, 2)
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::cast(
                    Who::You,
                    ObjectFilter::spell().with_type(CardType::Creature),
                ),
                window: Window::ThisTurn,
            })),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ))
}
