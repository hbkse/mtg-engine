use crate::ids::GOBLIN_SCOUTS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Goblin Scouts: Create three 1/1 red Goblin Scout creature tokens with mountainwalk. (They can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let scout =
        CardDefinition::creature_token("Goblin Scout", &[Color::Red], &["Goblin", "Scout"], 1, 1)
            .with_keywords(&[Keyword::Mountainwalk]);
    CardDefinition::sorcery(GOBLIN_SCOUTS, "Goblin Scouts", "{3}{R}{R}")
        .spell(vec![], Effect::create_tokens(scout, 3))
}
