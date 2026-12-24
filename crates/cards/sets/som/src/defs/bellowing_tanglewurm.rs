use crate::helpers::*;
use crate::ids::BELLOWING_TANGLEWURM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;

// Bellowing Tanglewurm: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Other green creatures you control have intimidate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLOWING_TANGLEWURM,
        "Bellowing Tanglewurm",
        "{3}{G}{G}",
        &["Wurm"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(Ability::grant(
        creatures_you_control().color(Color::Green).other(),
        Keyword::Intimidate,
    ))
}
