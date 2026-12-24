use crate::helpers::*;
use crate::ids::ABANDONED_OUTPOST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Abandoned Outpost: This land enters tapped.
// {T}: Add {W}.
// {T}, Sacrifice this land: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(ABANDONED_OUTPOST, "Abandoned Outpost")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(sacrifice_for_any_color())
}
