use crate::helpers::*;
use crate::ids::HEARTH_CHARM;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Hearth Charm: Choose one —
// • Destroy target artifact creature.
// • Attacking creatures get +1/+0 until end of turn.
// • Target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEARTH_CHARM, "Hearth Charm", "{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            pump_all(ObjectFilter::creature().attacking(), Amount::Fixed(1)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        ),
    ])
}
