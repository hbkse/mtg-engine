use crate::helpers::*;
use crate::ids::BURROG_BANEMAKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Burrog Banemaker: Deathtouch
// {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURROG_BANEMAKER,
        "Burrog Banemaker",
        "{B}",
        &["Frog", "Warlock"],
        1,
        1,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
    )
}
