use crate::helpers::land_you_control;
use crate::ids::SANDBENDERS_STORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sandbenders' Storm: Choose one —
// • Destroy target creature with power 4 or greater.
// • Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SANDBENDERS_STORM, "Sandbenders' Storm", "{3}{W}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![land_you_control()], Effect::earthbend(0, 3)),
    ])
}
