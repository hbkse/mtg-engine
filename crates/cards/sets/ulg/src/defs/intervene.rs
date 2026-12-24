use crate::ids::INTERVENE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intervene: Counter target spell that targets a creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTERVENE, "Intervene", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().targeting(ObjectFilter::creature()),
        )],
        Effect::counter(0),
    )
}
