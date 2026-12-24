use crate::helpers::*;
use crate::ids::ANOINTED_CHORISTER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Anointed Chorister: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// {4}{W}: This creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANOINTED_CHORISTER,
        "Anointed Chorister",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::activated(vec![mana("{4}{W}")], vec![], Effect::pump_self(3, 3))
            .with_text("{4}{W}: This creature gets +3/+3 until end of turn."),
    )
}
