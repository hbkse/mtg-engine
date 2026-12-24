use crate::ids::SKY_DIAMOND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Blue;

// Sky Diamond: This artifact enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKY_DIAMOND, "Sky Diamond", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Blue))
}
