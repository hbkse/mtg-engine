use crate::ids::HOLY_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Holy Light: Nonwhite creatures get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOLY_LIGHT, "Holy Light", "{2}{W}").spell(
        vec![],
        Effect::pump(
            Objects::Matching(ObjectFilter::creature().not_color(Color::White)),
            -1,
            -1,
        ),
    )
}
