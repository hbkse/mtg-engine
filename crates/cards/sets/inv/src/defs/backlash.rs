use crate::ids::BACKLASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Backlash: Tap target untapped creature. That creature deals damage equal to its power to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BACKLASH, "Backlash", "{1}{B}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().tapped(false))],
        Effect::seq(vec![
            Effect::Tap(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::ItsController,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
