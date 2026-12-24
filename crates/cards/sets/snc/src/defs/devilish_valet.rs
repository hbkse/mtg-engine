use crate::helpers::*;
use crate::ids::DEVILISH_VALET;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Devilish Valet: Trample, haste
// Alliance — Whenever another creature you control enters, double this creature's power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVILISH_VALET,
        "Devilish Valet",
        "{2}{R}",
        &["Devil", "Warrior"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(
        // Rule 701.10a: doubling power gives +X/+0, X its power as the
        // effect begins.
        Ability::triggered(
            another_creature_enters(),
            vec![],
            Effect::double_power(Objects::This),
        )
        .with_text("Alliance — Whenever another creature you control enters, double this creature's power until end of turn."),
    )
}
