use crate::helpers::*;
use crate::ids::AMBLING_STORMSHELL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ambling Stormshell: Ward {2}
// Whenever this creature attacks, put three stun counters on it and draw three cards. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// Whenever you cast a Turtle spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBLING_STORMSHELL,
        "Ambling Stormshell",
        "{3}{U}{U}",
        &["Turtle"],
        5,
        9,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: stun(),
                    count: Amount::Fixed(3),
                },
                Effect::draw(3),
            ]),
        )
        .with_text(
            "Whenever this creature attacks, put three stun counters on it and draw three cards.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Turtle")),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a Turtle spell, untap this creature."),
    )
}
