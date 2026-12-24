use crate::ids::LAQUATUSS_DISDAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Laquatus's Disdain: Counter target spell cast from a graveyard.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAQUATUSS_DISDAIN, "Laquatus's Disdain", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().cast_from(FilterZone::Graveyard),
        )],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
