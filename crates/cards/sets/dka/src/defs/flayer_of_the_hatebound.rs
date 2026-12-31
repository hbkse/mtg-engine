use crate::helpers::this_or;
use crate::ids::FLAYER_OF_THE_HATEBOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Flayer of the Hatebound: Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
// Whenever this creature or another creature enters from your graveyard, that creature deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAYER_OF_THE_HATEBOUND, "Flayer of the Hatebound", "{5}{R}", &["Devil"], 4, 2)
        .with_ability(Ability::undying())
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::enters(this_or(ObjectFilter::creature().you_own()))
                        .with(EventPredicate::From(FilterZone::Graveyard)),
                ),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Whenever this creature or another creature enters from your graveyard, that creature deals damage equal to its power to any target."),
        )
}
