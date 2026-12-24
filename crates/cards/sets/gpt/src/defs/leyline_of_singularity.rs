use crate::helpers::*;
use crate::ids::LEYLINE_OF_SINGULARITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;

// Leyline of Singularity: If this card is in your opening hand, you may begin the game with it on the battlefield.
// All nonland permanents are legendary.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        LEYLINE_OF_SINGULARITY,
        "Leyline of Singularity",
        "{2}{U}{U}",
    )
    .with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield(),
    ))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: nonland_permanent(),
        changes: CharacteristicChanges {
            add_supertypes: vec![Supertype::Legendary],
            ..Default::default()
        },
    }))
}
