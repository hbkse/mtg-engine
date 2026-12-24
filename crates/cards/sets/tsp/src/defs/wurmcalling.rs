use crate::ids::WURMCALLING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mana::Color;

// Wurmcalling: Buyback {2}{G} (You may pay an additional {2}{G} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Create an X/X green Wurm creature token.
pub fn card() -> CardDefinition {
    // Scryfall has no X/X green Wurm token (Time Spiral printed no tokens),
    // so the token stays inline (rule 111.4: its size set as it's created).
    let wurm = CardDefinition::creature_token("Wurm", &[Color::Green], &["Wurm"], 0, 0);
    CardDefinition::sorcery(WURMCALLING, "Wurmcalling", "{X}{G}")
        .with_ability(Ability::buyback("{2}{G}"))
        .spell(
            vec![],
            Effect::sized_tokens(wurm, Amount::Fixed(1), Amount::X),
        )
}
