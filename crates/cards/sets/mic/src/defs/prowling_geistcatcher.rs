use crate::helpers::*;
use crate::ids::PROWLING_GEISTCATCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prowling Geistcatcher: Whenever you sacrifice another creature, exile it. If that creature was a token, put a +1/+1 counter on this creature.
// When this creature leaves the battlefield, return each card exiled with it to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLING_GEISTCATCHER,
        "Prowling Geistcatcher",
        "{3}{B}",
        &["Human", "Rogue"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().other()),
            vec![],
            Effect::seq(vec![
                Effect::ExileWithSource(Objects::Triggering),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Any).token(true),
                    },
                    plus_one_counter_on(Objects::This),
                ),
            ]),
        )
        .with_text("Whenever you sacrifice another creature, exile it. If that creature was a token, put a +1/+1 counter on this creature."),
    )
    // Rule 607.2a: linked to the ability above.
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::put_onto_battlefield(Objects::ExiledWithThis),
        )
        .with_text("When this creature leaves the battlefield, return each card exiled with it to the battlefield under your control."),
    )
}
