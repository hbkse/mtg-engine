use crate::ids::CURSE_OF_CONFORMITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Conformity: Enchant player
// Nonlegendary creatures enchanted player controls have base power and toughness 3/3 and lose all creature types.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_CONFORMITY,
        "Curse of Conformity",
        "{4}{W}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    // Rules 613.1d / 613.4b.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature()
            .not_supertype(Supertype::Legendary)
            .controlled_by_enchanted_player(),
        changes: CharacteristicChanges {
            set_base_pt: Some((3, 3)),
            lose_all_creature_types: true,
            ..Default::default()
        },
    }))
}
