use crate::ids::GALLANTRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gallantry: Target blocking creature gets +4/+4 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GALLANTRY, "Gallantry", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::seq(vec![
            Effect::pump(Objects::Target(0), 4, 4),
            Effect::draw(1),
        ]),
    )
}
