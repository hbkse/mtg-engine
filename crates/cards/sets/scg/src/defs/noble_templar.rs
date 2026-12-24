use crate::ids::NOBLE_TEMPLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Noble Templar: Vigilance
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOBLE_TEMPLAR,
        "Noble Templar",
        "{5}{W}",
        &["Human", "Cleric", "Soldier"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
