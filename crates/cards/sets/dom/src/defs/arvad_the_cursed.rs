use crate::helpers::*;
use crate::ids::ARVAD_THE_CURSED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};

// Arvad the Cursed: Deathtouch, lifelink
// Other legendary creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARVAD_THE_CURSED,
        "Arvad the Cursed",
        "{3}{W}{B}",
        &["Vampire", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(Ability::anthem(
        creatures_you_control()
            .supertype(Supertype::Legendary)
            .other(),
        2,
        2,
    ))
}
