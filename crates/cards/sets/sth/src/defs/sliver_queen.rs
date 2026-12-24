use crate::helpers::*;
use crate::ids::SLIVER_QUEEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sliver Queen: {2}: Create a 1/1 colorless Sliver creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIVER_QUEEN,
        "Sliver Queen",
        "{W}{U}{B}{R}{G}",
        &["Sliver"],
        7,
        7,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::create_tokens(
                CardDefinition::creature_token("Sliver", &[], &["Sliver"], 1, 1),
                1,
            ),
        )
        .with_text("{2}: Create a 1/1 colorless Sliver creature token."),
    )
}
