use crate::helpers::*;
use crate::ids::TIDAL_WAVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Tidal Wave: Create a 5/5 blue Wall creature token with defender. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let wall = CardDefinition::creature_token("Wall", &[Color::Blue], &["Wall"], 5, 5)
        .with_keywords(&[Keyword::Defender]);
    CardDefinition::instant(TIDAL_WAVE, "Tidal Wave", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(wall, 1).named("created"),
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ]),
    )
}
