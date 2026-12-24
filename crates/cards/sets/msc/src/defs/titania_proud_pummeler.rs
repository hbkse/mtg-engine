use crate::helpers::*;
use crate::ids::TITANIA_PROUD_PUMMELER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Titania, Proud Pummeler: First strike
// Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// Other creatures you control have melee.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITANIA_PROUD_PUMMELER,
        "Titania, Proud Pummeler",
        "{3}{R}",
        &["Human", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::melee())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::melee()),
    }))
}
