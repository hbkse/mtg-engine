use crate::helpers::*;
use crate::ids::SPUR_GRAPPLER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Spur Grappler: This creature gets +2/+1 as long as you control no untapped lands.
pub fn card() -> CardDefinition {
    // "You control no untapped lands."
    let no_untapped_lands = Condition::Not(Box::new(one_exists(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .tapped(false)
            .you_control(),
    )));
    CardDefinition::creature(SPUR_GRAPPLER, "Spur Grappler", "{2}{R}", &["Beast"], 2, 1)
        .with_ability(self_static(
            no_untapped_lands,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        ))
}
