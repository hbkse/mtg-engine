use crate::ids::STEADFAST_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Vigilance
// Eternalize {4}{W}{W} ({4}{W}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Cleric with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_SENTINEL,
        "Steadfast Sentinel",
        "{3}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::eternalize("{4}{W}{W}"))
}
