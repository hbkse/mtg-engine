use crate::ids::OMNISCIENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Omniscience: You may cast spells from your hand without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMNISCIENCE, "Omniscience", "{7}{U}{U}{U}").with_ability(
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_hand().you_control(),
            cast_only: true,
            free: true,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }),
    )
}
