use crate::helpers::*;
use crate::ids::THE_SWARMLORD;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// The Swarmlord: Rapid Regeneration — The Swarmlord enters with two +1/+1 counters on it for each time you've cast your commander from the command zone this game.
// Xenos Cunning — Whenever a creature you control with a counter on it dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_SWARMLORD, "The Swarmlord", "{3}{G}{U}{R}", &["Tyranid"], 5, 5)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Scaled(
                Box::new(Amount::times_commander_cast()),
                2,
            ),
            condition: None,
        }))
        .with_ability(Ability::triggered(Trigger::dies(creatures_you_control().with_any_counter()), vec![], Effect::draw(1)).with_text("Xenos Cunning — Whenever a creature you control with a counter on it dies, draw a card."))
}
