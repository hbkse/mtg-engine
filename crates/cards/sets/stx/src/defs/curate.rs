use crate::ids::CURATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Curate: Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CURATE, "Curate", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::surveil(2), Effect::draw(1)]),
    )
}
