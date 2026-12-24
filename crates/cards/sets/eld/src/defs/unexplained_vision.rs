use crate::helpers::*;
use crate::ids::UNEXPLAINED_VISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Unexplained Vision: Draw three cards.
// Adamant — If at least three blue mana was spent to cast this spell, scry 3. (Look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNEXPLAINED_VISION, "Unexplained Vision", "{4}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(3),
            Effect::when(adamant(ManaType::Blue), Effect::scry(3)),
        ]),
    )
}
