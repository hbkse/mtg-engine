use crate::helpers::{mana, plus_one_counter};
use crate::ids::REPEAT_OFFENDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Repeat Offender: {2}{B}: If this creature is suspected, put a +1/+1 counter on it. Otherwise, suspect it. (A suspected creature has menace and can't block.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(REPEAT_OFFENDER, "Repeat Offender", "{1}{B}", &["Human", "Assassin"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}")],
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature().suspected(true),
                    },
                    plus_one_counter(Objects::This),
                    Effect::suspect(Objects::This),
                ),
            )
            .with_text("{2}{B}: If this creature is suspected, put a +1/+1 counter on it. Otherwise, suspect it."),
        )
}
