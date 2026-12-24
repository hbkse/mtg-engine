use crate::helpers::*;
use crate::ids::RECLUSIVE_TAXIDERMIST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Reclusive Taxidermist: This creature gets +3/+2 as long as there are four or more creature cards in your graveyard.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECLUSIVE_TAXIDERMIST,
        "Reclusive Taxidermist",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(creature_card_in_your_graveyard()),
            n: 4,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
