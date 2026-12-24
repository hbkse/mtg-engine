use crate::helpers::*;
use crate::ids::VOICE_OF_THE_WOODS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Voice of the Woods: Tap five untapped Elves you control: Create a 7/7 green Elemental creature token with trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOICE_OF_THE_WOODS,
        "Voice of the Woods",
        "{3}{G}{G}",
        &["Elf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Elf").you_control(), 5)],
            vec![],
            Effect::create_tokens(
                // Scryfall has no token for this one (no Onslaught tokens).
                CardDefinition::creature_token("Elemental", &[Color::Green], &["Elemental"], 7, 7)
                    .with_keywords(&[Keyword::Trample]),
                1,
            ),
        )
        .with_text("Tap five untapped Elves you control: Create a 7/7 green Elemental creature token with trample."),
    )
}
