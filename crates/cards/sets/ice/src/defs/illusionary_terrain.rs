use crate::ids::ILLUSIONARY_TERRAIN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Illusionary Terrain: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// As this enchantment enters, choose two basic land types.
// Basic lands of the first chosen type are the second chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ILLUSIONARY_TERRAIN, "Illusionary Terrain", "{U}{U}")
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::SecondBasicLandType,
        ))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic)
                .chosen_type(),
            changes: CharacteristicChanges {
                set_second_chosen_type: true,
                ..Default::default()
            },
        }))
}
