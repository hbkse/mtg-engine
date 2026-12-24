use crate::helpers::*;
use crate::ids::TUKTUK_THE_EXPLORER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tuktuk the Explorer: Haste
// When Tuktuk the Explorer dies, create Tuktuk the Returned, a legendary 5/5 colorless Goblin Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUKTUK_THE_EXPLORER,
        "Tuktuk the Explorer",
        "{2}{R}",
        &["Goblin"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("roe", crate::token_ids::TUKTUK_THE_RETURNED),
            1,
        ))
        .with_text("When Tuktuk the Explorer dies, create Tuktuk the Returned, a legendary 5/5 colorless Goblin Golem artifact creature token."),
    )
}
