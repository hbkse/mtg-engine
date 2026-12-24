use crate::helpers::*;
use crate::ids::DARKLIT_GARGOYLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Darklit Gargoyle: Flying
// {B}: This creature gets +2/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKLIT_GARGOYLE,
        "Darklit Gargoyle",
        "{1}{W}",
        &["Gargoyle"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(2, -1))
            .with_text("{B}: This creature gets +2/-1 until end of turn."),
    )
}
