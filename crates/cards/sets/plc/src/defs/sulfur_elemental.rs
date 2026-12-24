use crate::ids::SULFUR_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sulfur Elemental: Flash
// Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// White creatures get +1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULFUR_ELEMENTAL,
        "Sulfur Elemental",
        "{2}{R}",
        &["Elemental"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::SplitSecond])
    // Every player's white creatures.
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Color::White),
        1,
        -1,
    ))
}
