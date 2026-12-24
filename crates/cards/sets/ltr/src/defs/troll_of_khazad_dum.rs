use crate::ids::TROLL_OF_KHAZAD_DUM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Troll of Khazad-dûm: This creature can't be blocked except by three or more creatures.
// Swampcycling {1} ({1}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROLL_OF_KHAZAD_DUM,
        "Troll of Khazad-dûm",
        "{5}{B}",
        &["Troll"],
        6,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
    .with_ability(Ability::typecycling("Swamp", "{1}"))
}
