use crate::helpers::*;
use crate::ids::GHOSTLY_CHANGELING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ghostly Changeling: Changeling (This card is every creature type.)
// {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOSTLY_CHANGELING,
        "Ghostly Changeling",
        "{2}{B}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Changeling])
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
    )
}
