use crate::helpers::*;
use crate::ids::GIGANTOAD;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gigantoad: As long as you control seven or more lands, this creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIGANTOAD, "Gigantoad", "{3}{G}", &["Frog"], 4, 4).with_ability(
        self_static(
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 7),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ),
    )
}
