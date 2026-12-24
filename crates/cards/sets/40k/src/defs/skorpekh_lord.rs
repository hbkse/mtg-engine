use crate::ids::SKORPEKH_LORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Skorpekh Lord: Menace
// Command Protocols — Other artifact creatures you control get +1/+0 and have menace.
// Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_control()
            .other()
    };
    CardDefinition::creature(
        SKORPEKH_LORD,
        "Skorpekh Lord",
        "{2}{B}",
        &["Necron", "Noble"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::anthem(others(), 1, 0))
    .with_ability(Ability::grant(others(), Keyword::Menace))
    .with_ability(Ability::unearth("{2}{B}"))
}
