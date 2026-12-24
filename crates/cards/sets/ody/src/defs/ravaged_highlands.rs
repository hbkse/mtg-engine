use crate::helpers::*;
use crate::ids::RAVAGED_HIGHLANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Ravaged Highlands: This land enters tapped.
// {T}: Add {R}.
// {T}, Sacrifice this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(RAVAGED_HIGHLANDS, "Ravaged Highlands")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(sacrifice_for_any_color())
}
