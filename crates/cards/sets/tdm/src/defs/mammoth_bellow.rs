use crate::helpers::*;
use crate::ids::MAMMOTH_BELLOW;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mammoth Bellow: Create a 5/5 green Elephant creature token.
// Harmonize {5}{G}{U}{R} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAMMOTH_BELLOW, "Mammoth Bellow", "{2}{G}{U}{R}")
        .spell(
            vec![],
            Effect::create_tokens(token("tdm", token_ids::ELEPHANT_5_5_GREEN), 1),
        )
        .with_ability(Ability::harmonize("{5}{G}{U}{R}"))
}
