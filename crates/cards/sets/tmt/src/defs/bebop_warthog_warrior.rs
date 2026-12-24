use crate::ids::BEBOP_WARTHOG_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bebop, Warthog Warrior: Menace (This creature can't be blocked except by two or more creatures.)
// Rhinos you control have menace.
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEBOP_WARTHOG_WARRIOR,
        "Bebop, Warthog Warrior",
        "{4}{B}",
        &["Boar", "Mutant", "Warrior"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Rhino").you_control(),
        Keyword::Menace,
    ))
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
