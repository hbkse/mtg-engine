use crate::ids::HOGAAK_ARISEN_NECROPOLIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Hogaak, Arisen Necropolis: You can't spend mana to cast this spell.
// Convoke, delve (Each creature you tap while casting this spell pays for {1} or one mana of that creature's color. Each card you exile from your graveyard pays for {1}.)
// You may cast this card from your graveyard.
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOGAAK_ARISEN_NECROPOLIS,
        "Hogaak, Arisen Necropolis",
        "{5}{B/G}{B/G}",
        &["Avatar"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::cant_spend_mana_to_cast())
    .with_keywords(&[Keyword::Convoke, Keyword::Delve])
    .with_ability(Ability::may_cast_this_from(FilterZone::Graveyard))
    .with_keywords(&[Keyword::Trample])
}
