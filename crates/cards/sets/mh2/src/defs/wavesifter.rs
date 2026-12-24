use crate::ids::WAVESIFTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wavesifter: Flying
// When this creature enters, investigate twice. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Evoke {G}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAVESIFTER, "Wavesifter", "{3}{G}{U}", &["Elemental"], 3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::investigate(),
                Effect::investigate(),
            ]))
            .with_text("When this creature enters, investigate twice."),
        )
        .evoke("{G}{U}")
}
