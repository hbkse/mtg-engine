use crate::helpers::*;
use crate::ids::REGENTS_AUTHORITY;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Regent's Authority: Target creature gets +2/+2 until end of turn. If it's an enchantment creature or legendary creature, instead put a +1/+1 counter on it and it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REGENTS_AUTHORITY, "Regent's Authority", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::creature().with(Predicate::Type(vec![CardType::Enchantment])),
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                ]),
            },
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::pump(0, 1, 1),
            ]),
            Effect::pump(0, 2, 2),
        ),
    )
}
