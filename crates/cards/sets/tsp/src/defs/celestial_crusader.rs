use crate::ids::CELESTIAL_CRUSADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Celestial Crusader: Flash
// Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Flying
// Other white creatures get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_CRUSADER,
        "Celestial Crusader",
        "{2}{W}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::SplitSecond, Keyword::Flying])
    // Every player's other white creatures.
    .with_ability(Ability::anthem(
        ObjectFilter::creature().color(Color::White).other(),
        1,
        1,
    ))
}
