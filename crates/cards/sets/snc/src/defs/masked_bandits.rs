use crate::helpers::*;
use crate::ids::MASKED_BANDITS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Masked Bandits: Vigilance
// Menace (This creature can't be blocked except by two or more creatures.)
// {2}, Exile this card from your hand: Target land gains "{T}: Add {B}, {R}, or {G}" until this card is cast from exile. You may cast this card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASKED_BANDITS,
        "Masked Bandits",
        "{3}{B}{R}{G}",
        &["Raccoon", "Rogue"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(exile_from_hand_land_mana([Black, Red, Green]))
}
