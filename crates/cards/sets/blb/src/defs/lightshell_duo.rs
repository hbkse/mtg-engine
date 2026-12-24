use crate::ids::LIGHTSHELL_DUO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lightshell Duo: Prowess. When this creature enters, surveil 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTSHELL_DUO,
        "Lightshell Duo",
        "{3}{U}",
        &["Rat", "Otter"],
        3,
        4,
    )
    .with_ability(Ability::prowess())
    .with_ability(Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)"))
}
