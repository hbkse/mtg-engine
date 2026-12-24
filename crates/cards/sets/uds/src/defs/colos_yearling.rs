use crate::helpers::*;
use crate::ids::COLOS_YEARLING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Colos Yearling: Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLOS_YEARLING,
        "Colos Yearling",
        "{2}{R}",
        &["Goat", "Beast"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Mountainwalk])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
