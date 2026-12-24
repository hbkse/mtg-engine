use crate::ids::MUKOTAI_AMBUSHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Mukotai Ambusher: Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUKOTAI_AMBUSHER,
        "Mukotai Ambusher",
        "{3}{B}",
        &["Rat", "Ninja"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ninjutsu("{1}{B}"))
    .with_keywords(&[Keyword::Lifelink])
}
