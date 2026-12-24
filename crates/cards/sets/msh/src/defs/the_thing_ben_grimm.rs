use crate::ids::THE_THING_BEN_GRIMM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// The Thing, Ben Grimm: Trample
// Whenever one or more Heroes you control deal damage to a player, put two +1/+1 counters on The Thing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_THING_BEN_GRIMM,
        "The Thing, Ben Grimm",
        "{5}{G}",
        &["Human", "Hero"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    // Rule 603.2c: once for the damage dealt at the same time, however
    // many Heroes deal it (to any player: `by(Who::Any)` needs a player).
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::permanent().subtype("Hero").you_control())
                    .by(Who::Any),
            ),
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Whenever one or more Heroes you control deal damage to a player, put two +1/+1 counters on The Thing."),
    )
}
