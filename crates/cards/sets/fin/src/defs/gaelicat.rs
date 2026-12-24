use crate::helpers::*;
use crate::ids::GAELICAT;
use mtg_engine_core::ability::{
    Keyword::{Flying, Vigilance},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gaelicat: Flying, vigilance
// As long as you control two or more artifacts, this creature gets +2/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAELICAT, "Gaelicat", "{2}{W}", &["Cat"], 1, 3)
        .with_keywords(&[Flying, Vigilance])
        .with_ability(self_static(
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
                2,
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
}
