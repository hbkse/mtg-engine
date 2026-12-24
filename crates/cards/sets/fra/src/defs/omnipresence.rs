use crate::ids::OMNIPRESENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Omnipresence: You may cast spells with mana value less than or equal to the number of creatures you control from your hand without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OMNIPRESENCE, "Omnipresence", "{5}{G}{G}{G}").with_ability(
        Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_hand()
                .you_control()
                .max_mana_value_amount(Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control()),
                    what: Aggregate::Count,
                }),
            cast_only: true,
            free: true,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }),
    )
}
