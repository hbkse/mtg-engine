use crate::helpers::*;
use crate::ids::SCORIA_CAT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Scoria Cat: This creature gets +3/+3 as long as you control no untapped lands.
pub fn card() -> CardDefinition {
    // "You control no untapped lands."
    let no_untapped_lands = Condition::Not(Box::new(one_exists(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .tapped(false)
            .you_control(),
    )));
    CardDefinition::creature(SCORIA_CAT, "Scoria Cat", "{3}{R}{R}", &["Cat"], 3, 3).with_ability(
        self_static(
            no_untapped_lands,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ),
    )
}
