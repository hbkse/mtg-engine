use crate::ids::ERRAND_OF_DUTY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Errand of Duty: Create a 1/1 white Knight creature token with banding. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    // Scryfall has no 1/1 white Knight token card with banding.
    let knight = CardDefinition::creature_token("Knight", &[Color::White], &["Knight"], 1, 1)
        .with_keywords(&[Keyword::Banding]);
    CardDefinition::instant(ERRAND_OF_DUTY, "Errand of Duty", "{1}{W}")
        .spell(vec![], Effect::create_tokens(knight, 1))
}
