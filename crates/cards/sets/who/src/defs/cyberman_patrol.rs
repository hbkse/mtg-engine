use crate::helpers::{creatures_you_control, have};
use crate::ids::CYBERMAN_PATROL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// Cyberman Patrol: Artifact creatures you control have afflict 3. (Whenever a creature with afflict 3 becomes blocked, defending player loses 3 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYBERMAN_PATROL,
        "Cyberman Patrol",
        "{2}",
        &["Cyberman"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(have(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        Ability::afflict(3),
    ))
}
