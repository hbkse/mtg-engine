use crate::ids::SUSAN_FOREMAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Susan Foreman: If you would planeswalk, instead look at the top two cards of your planar deck, put one on the bottom of your planar deck and the other on top, then planeswalk.
// {T}: Add {G}.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    // Outside a Planechase game there are no planar decks and nobody
    // planeswalks (rule 901.1), so "If you would planeswalk, ..." has nothing
    // to replace.
    CardDefinition::creature(
        SUSAN_FOREMAN,
        "Susan Foreman",
        "{1}{G}",
        &["Time Lord"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_keywords(&[Keyword::DoctorsCompanion])
}
