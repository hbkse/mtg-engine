use crate::ids::KRANG_UTROM_WARLORD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Krang, Utrom Warlord: Flying, trample, indestructible, haste
// Other artifact creatures you control have flying, trample, indestructible, and haste.
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_control()
            .other()
    };
    let mut card = CardDefinition::creature(
        KRANG_UTROM_WARLORD,
        "Krang, Utrom Warlord",
        "{9}",
        &["Utrom", "Robot"],
        9,
        9,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying, Trample, Indestructible, Haste]);
    for keyword in [Flying, Trample, Indestructible, Haste] {
        card = card.with_ability(Ability::grant(others(), keyword));
    }
    card
}
