use crate::ids::ALARUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alarum: Untap target nonattacking creature. It gets +1/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALARUM, "Alarum", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().except(ObjectFilter::creature().attacking()),
        )],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 1, 3),
        ]),
    )
}
