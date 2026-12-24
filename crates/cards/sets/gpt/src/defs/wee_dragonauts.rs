use crate::helpers::*;
use crate::ids::WEE_DRAGONAUTS;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wee Dragonauts: Flying
// Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEE_DRAGONAUTS,
        "Wee Dragonauts",
        "{1}{U}{R}",
        &["Faerie", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn."),
    )
}
