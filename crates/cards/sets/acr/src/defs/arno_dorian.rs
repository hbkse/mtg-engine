use crate::ids::ARNO_DORIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Arno Dorian: Deathtouch
// Other Assassins you control get +2/+0.
// Disguise {B}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARNO_DORIAN,
        "Arno Dorian",
        "{2}{B}{R}",
        &["Human", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Assassin")
            .you_control()
            .other(),
        2,
        0,
    ))
    .with_ability(Ability::disguise("{B}{R}"))
}
