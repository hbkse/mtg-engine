use crate::ids::ACHILLES_DAVENPORT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Achilles Davenport: Freerunning {U}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Menace (This creature can't be blocked except by two or more creatures.)
// Other Assassins you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACHILLES_DAVENPORT,
        "Achilles Davenport",
        "{2}{U}{B}",
        &["Human", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::freerunning("{U}{B}"))
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Assassin")
            .you_control()
            .other(),
        1,
        1,
    ))
}
