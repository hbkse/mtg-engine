use crate::ids::FIRE_DIAMOND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Red;

// Fire Diamond: This artifact enters tapped.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIRE_DIAMOND, "Fire Diamond", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Red))
}
