use crate::ids::ONE_WITH_THE_MULTIVERSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// One with the Multiverse: You may look at the top card of your library any time.
// You may play lands and cast spells from the top of your library.
// Once during each of your turns, you may cast a spell from your hand or the top of your library without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        ONE_WITH_THE_MULTIVERSE,
        "One with the Multiverse",
        "{6}{U}{U}",
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::in_zone(FilterZone::Any)
            .you_control()
            .any_of(vec![
                ObjectFilter::card_in_hand(),
                ObjectFilter::card_in_library().top_of_library(),
            ]),
        cast_only: true,
        free: true,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
