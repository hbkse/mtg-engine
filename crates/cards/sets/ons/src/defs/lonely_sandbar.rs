use crate::ids::LONELY_SANDBAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Lonely Sandbar: This land enters tapped.
// {T}: Add {U}.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::land(LONELY_SANDBAR, "Lonely Sandbar")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(Ability::cycling("{U}"))
}
