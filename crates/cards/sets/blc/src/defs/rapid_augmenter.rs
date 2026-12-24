use crate::helpers::*;
use crate::ids::RAPID_AUGMENTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Rapid Augmenter: Haste
// Whenever another creature you control with base power 1 enters, it gains haste until end of turn.
// Whenever another creature you control enters, if it wasn't cast, put a +1/+1 counter on this creature and this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    // Rule 208.4b: its power after effects that set it, before those that
    // modify it.
    let base_power = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::BasePower,
    };
    CardDefinition::creature(
        RAPID_AUGMENTER,
        "Rapid Augmenter",
        "{1}{U}{R}",
        &["Otter", "Artificer"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                creatures_you_control()
                    .other()
                    .amount_for_it_at_least(base_power(), 1)
                    .except(ObjectFilter::creature().amount_for_it_at_least(base_power(), 2)),
            ),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Haste),
        )
        .with_text("Whenever another creature you control with base power 1 enters, it gains haste until end of turn."),
    )
    .with_ability(
        Ability::triggered_if(
            another_creature_enters(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).with(Predicate::WasCast),
            })),
            vec![],
            Effect::seq(vec![
                plus_one(Objects::This, 1),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever another creature you control enters, if it wasn't cast, put a +1/+1 counter on this creature and this creature can't be blocked this turn."),
    )
}
