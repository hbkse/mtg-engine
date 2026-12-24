use crate::helpers::*;
use crate::ids::BLINK_DOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Blink Dog: Double strike
// Teleport — {3}{W}: This creature phases out. (Treat it and anything attached to it as though they don't exist until your next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLINK_DOG, "Blink Dog", "{2}{W}", &["Dog"], 1, 1)
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}")],
                vec![],
                Effect::phase_out(Objects::This),
            )
            .with_text("Teleport — {3}{W}: This creature phases out."),
        )
}
