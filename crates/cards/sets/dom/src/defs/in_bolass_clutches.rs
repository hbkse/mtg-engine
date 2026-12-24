use crate::ids::IN_BOLASS_CLUTCHES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// In Bolas's Clutches: Enchant permanent
// You control enchanted permanent.
// Enchanted permanent is legendary.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        IN_BOLASS_CLUTCHES,
        "In Bolas's Clutches",
        "{4}{U}{U}",
        ObjectFilter::permanent(),
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_supertypes: vec![Supertype::Legendary],
            ..Default::default()
        },
    }))
}
