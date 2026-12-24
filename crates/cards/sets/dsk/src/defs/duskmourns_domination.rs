use crate::ids::DUSKMOURNS_DOMINATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Duskmourn's Domination: Enchant creature
// You control enchanted creature.
// Enchanted creature gets -3/-0 and loses all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DUSKMOURNS_DOMINATION,
        "Duskmourn's Domination",
        "{4}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
    .with_ability(crate::helpers::becomes(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    }))
}
