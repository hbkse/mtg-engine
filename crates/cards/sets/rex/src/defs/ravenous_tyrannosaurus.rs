use crate::helpers::*;
use crate::ids::RAVENOUS_TYRANNOSAURUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ravenous Tyrannosaurus: Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with three times that many +1/+1 counters on it.)
// Whenever this creature attacks, it deals damage equal to its power to up to one other target creature. Excess damage is dealt to that creature's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_TYRANNOSAURUS,
        "Ravenous Tyrannosaurus",
        "{4}{R}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_ability(Ability::devour(3))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::DealDamageWithExcessTo {
                from: Objects::This,
                to: Objects::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                excess_to: PlayerRef::ControllerOfTarget(0),
            },
        )
        .with_text("Whenever this creature attacks, it deals damage equal to its power to up to one other target creature. Excess damage is dealt to that creature's controller instead."),
    )
}
