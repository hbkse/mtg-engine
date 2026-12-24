use crate::ids::TEXTBOOK_TABULATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Textbook Tabulator: Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEXTBOOK_TABULATOR,
        "Textbook Tabulator",
        "{2}{U}",
        &["Frog", "Wizard"],
        0,
        3,
    )
    .with_ability(Ability::increment())
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
}
