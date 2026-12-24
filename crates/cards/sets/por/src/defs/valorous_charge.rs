use crate::ids::VALOROUS_CHARGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Valorous Charge: White creatures get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VALOROUS_CHARGE, "Valorous Charge", "{1}{W}{W}").spell(
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().color(Color::White)),
            2,
            0,
        ),
    )
}
