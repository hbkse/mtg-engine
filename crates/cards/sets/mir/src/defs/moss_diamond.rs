use crate::ids::MOSS_DIAMOND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Green;

// Moss Diamond: This artifact enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOSS_DIAMOND, "Moss Diamond", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Green))
}
