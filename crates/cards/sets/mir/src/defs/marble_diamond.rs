use crate::ids::MARBLE_DIAMOND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::White;

// Marble Diamond: This artifact enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MARBLE_DIAMOND, "Marble Diamond", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(White))
}
