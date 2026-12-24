use crate::ids::CHARCOAL_DIAMOND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Black;

// Charcoal Diamond: This artifact enters tapped.
// {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHARCOAL_DIAMOND, "Charcoal Diamond", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Black))
}
