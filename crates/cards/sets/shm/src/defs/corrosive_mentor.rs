use crate::helpers::*;
use crate::ids::CORROSIVE_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

// Corrosive Mentor: Black creatures you control have wither. (They deal damage to creatures in the form of -1/-1 counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORROSIVE_MENTOR,
        "Corrosive Mentor",
        "{2}{B}",
        &["Elemental", "Rogue"],
        1,
        3,
    )
    .with_ability(Ability::grant(
        creatures_you_control().color(Color::Black),
        Keyword::Wither,
    ))
}
