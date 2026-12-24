use crate::ids::CRUCIBLE_OF_WORLDS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Crucible of Worlds: You may play lands from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRUCIBLE_OF_WORLDS, "Crucible of Worlds", "{3}").with_ability(
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_graveyard()
                .you_control()
                .with_type(Land),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }),
    )
}
