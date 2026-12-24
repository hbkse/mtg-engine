use crate::ids::YARE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Yare: Target creature defending player controls gets +3/+0 until end of turn. That creature can block up to two additional creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YARE, "Yare", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
        )],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::restrict(Objects::Target(0), Restriction::block_additional(2)),
        ]),
    )
}
