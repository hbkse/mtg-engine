use crate::ids::NOXIOUS_NEWT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Noxious Newt: Deathtouch
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOXIOUS_NEWT,
        "Noxious Newt",
        "{1}{G}",
        &["Salamander"],
        1,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::tap_for_mana(Green))
}
