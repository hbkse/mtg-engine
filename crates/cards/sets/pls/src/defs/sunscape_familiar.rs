use crate::ids::SUNSCAPE_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sunscape Familiar: Defender (This creature can't attack.)
// Green spells and blue spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSCAPE_FAMILIAR,
        "Sunscape Familiar",
        "{1}{W}",
        &["Wall"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().color(Color::Green).color(Color::Blue),
        amount: 1,
        per: None,
    }))
}
