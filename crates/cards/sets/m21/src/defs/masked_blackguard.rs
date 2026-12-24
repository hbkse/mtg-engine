use crate::helpers::*;
use crate::ids::MASKED_BLACKGUARD;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Masked Blackguard: Flash (You may cast this spell any time you could cast an instant.)
// {2}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASKED_BLACKGUARD,
        "Masked Blackguard",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::activated(vec![mana("{2}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{2}{B}: This creature gets +1/+1 until end of turn."),
    )
}
