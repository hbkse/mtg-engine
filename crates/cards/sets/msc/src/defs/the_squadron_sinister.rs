use crate::ids::THE_SQUADRON_SINISTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// The Squadron Sinister: Flying, haste
// Other Villains you control get +2/+2 and have flying and haste.
// Mayhem {3}{U}{R} (You may cast this card from your graveyard for {3}{U}{R} if you discarded it this turn. Timing rules still apply.)
pub fn card() -> CardDefinition {
    let other_villains = || {
        ObjectFilter::permanent()
            .subtype("Villain")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        THE_SQUADRON_SINISTER,
        "The Squadron Sinister",
        "{5}{U}{R}",
        &["Human", "Villain"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::anthem(other_villains(), 2, 2))
    .with_ability(Ability::grant(other_villains(), Keyword::Flying))
    .with_ability(Ability::grant(other_villains(), Keyword::Haste))
    .with_ability(Ability::mayhem("{3}{U}{R}"))
}
