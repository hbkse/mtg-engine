use crate::helpers::*;
use crate::ids::LEYLINE_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Leyline Prowler: Deathtouch, lifelink
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEYLINE_PROWLER,
        "Leyline Prowler",
        "{1}{B}{G}",
        &["Nightmare", "Beast"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
