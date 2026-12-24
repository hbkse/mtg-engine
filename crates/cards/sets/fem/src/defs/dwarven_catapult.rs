use crate::helpers::*;
use crate::ids::DWARVEN_CATAPULT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Dwarven Catapult: Dwarven Catapult deals X damage divided evenly, rounded down, among all creatures target opponent controls.
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().controlled_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::instant(DWARVEN_CATAPULT, "Dwarven Catapult", "{X}{R}").spell(
        vec![TargetSpec::opponent()],
        // Rule 107.1a: X divided by the number of creatures, rounded down,
        // to each of them.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(theirs()),
            amount: Amount::Quotient {
                of: Box::new(Amount::X),
                by: Box::new(count(theirs())),
                round_up: false,
            },
        },
    )
}
