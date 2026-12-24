use crate::ids::WING_COMMANDO;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Wing Commando: Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WING_COMMANDO,
        "Wing Commando",
        "{2}{U}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::prowess())
}
