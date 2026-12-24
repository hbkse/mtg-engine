use crate::ids::MYSTIC_SPECULATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mystic Speculation: Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Scry 3. (Look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MYSTIC_SPECULATION, "Mystic Speculation", "{U}")
        .with_ability(Ability::buyback("{2}"))
        .spell(vec![], Effect::scry(3))
}
