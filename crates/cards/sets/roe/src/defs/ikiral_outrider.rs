use crate::ids::IKIRAL_OUTRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ikiral Outrider: Level up {4} ({4}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 1-3
// 2/6
// Vigilance
// LEVEL 4+
// 3/10
// Vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IKIRAL_OUTRIDER,
        "Ikiral Outrider",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(Ability::level_up("{4}"))
    .level_band(1, Some(3), 2, 6, vec![Ability::Keyword(Keyword::Vigilance)])
    .level_band(4, None, 3, 10, vec![Ability::Keyword(Keyword::Vigilance)])
}
