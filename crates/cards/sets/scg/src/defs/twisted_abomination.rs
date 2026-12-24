use crate::ids::TWISTED_ABOMINATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;

// Twisted Abomination: {B}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWISTED_ABOMINATION,
        "Twisted Abomination",
        "{5}{B}",
        &["Zombie", "Mutant"],
        5,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{B}").unwrap())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}: Regenerate this creature."),
    )
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
