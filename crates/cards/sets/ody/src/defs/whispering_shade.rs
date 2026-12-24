use crate::helpers::*;
use crate::ids::WHISPERING_SHADE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Whispering Shade: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPERING_SHADE,
        "Whispering Shade",
        "{3}{B}",
        &["Shade"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
