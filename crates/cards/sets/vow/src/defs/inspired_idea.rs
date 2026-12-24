use crate::ids::INSPIRED_IDEA;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Inspired Idea: Cleave {3}{U}{U} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Draw three cards. [Your maximum hand size is reduced by three for the rest of the game.]
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSPIRED_IDEA, "Inspired Idea", "{2}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                // Rule 402.2.
                Effect::for_the_rest_of_the_game(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::MaximumHandSizeChange(Amount::Fixed(-3)),
                )),
            ]),
        )
        // Rule 702.148: without the bracketed words.
        .with_cleave("{3}{U}{U}", vec![], Effect::draw(3))
}
