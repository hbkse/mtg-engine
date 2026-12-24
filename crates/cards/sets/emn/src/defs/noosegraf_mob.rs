use crate::helpers::*;
use crate::ids::NOOSEGRAF_MOB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Noosegraf Mob: This creature enters with five +1/+1 counters on it.
// Whenever a player casts a spell, remove a +1/+1 counter from this creature. If you do, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOOSEGRAF_MOB, "Noosegraf Mob", "{4}{B}{B}", &["Zombie"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(5),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                vec![],
                // A counter that isn't there can't be removed (rule 122.1),
                // so with none, or off the battlefield, nothing happens.
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::attached_self()
                            .with_counter(CounterKind::PlusOnePlusOne),
                    },
                    Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        },
                        Effect::create_tokens(token("emn", token_ids::ZOMBIE_2_2_BLACK), 1),
                    ]),
                ),
            )
            .with_text("Whenever a player casts a spell, remove a +1/+1 counter from this creature. If you do, create a 2/2 black Zombie creature token."),
        )
}
