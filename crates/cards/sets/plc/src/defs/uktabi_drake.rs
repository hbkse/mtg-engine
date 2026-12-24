use crate::ids::UKTABI_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Uktabi Drake: Flying, haste
// Echo {1}{G}{G} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(UKTABI_DRAKE, "Uktabi Drake", "{G}", &["Drake"], 2, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(Ability::echo("{1}{G}{G}"))
}
