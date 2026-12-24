use crate::helpers::*;
use crate::ids::DEATHLEAPER_TERROR_WEAPON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Deathleaper, Terror Weapon: Flash
// Haste
// Flesh Hooks — Creatures you control that entered this turn have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHLEAPER_TERROR_WEAPON,
        "Deathleaper, Terror Weapon",
        "{2}{R}{G}",
        &["Tyranid"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Haste])
    .with_ability(Ability::grant(
        creatures_you_control().entered_zone_this_turn(),
        Keyword::DoubleStrike,
    ))
}
