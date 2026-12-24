use crate::ids::LANDSCAPE_PAINTER_VIBRANT_IDEA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Landscape Painter: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Vibrant Idea: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LANDSCAPE_PAINTER_VIBRANT_IDEA,
        "Landscape Painter",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(LANDSCAPE_PAINTER_VIBRANT_IDEA, "Vibrant Idea", "{4}{U}")
            .spell(vec![], Effect::draw(2)),
    )
}
