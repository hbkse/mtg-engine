use crate::ids::GLORIOUS_GALE;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glorious Gale: Counter target creature spell. If it was a legendary spell, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLORIOUS_GALE, "Glorious Gale", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Creature),
        )],
        // "If it was a legendary spell": as it was on the stack (608.2h), whether
        // or not it could be countered.
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell().supertype(Supertype::Legendary),
            },
            Effect::seq(vec![Effect::counter(0), Effect::ring_tempts_you()]),
            Effect::counter(0),
        ),
    )
}
