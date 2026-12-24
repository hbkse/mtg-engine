use crate::helpers::*;
use crate::ids::PREDATORY_WURM;
use mtg_engine_core::ability::{Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Predatory Wurm: Vigilance (Attacking doesn't cause this creature to tap.)
// This creature gets +2/+2 as long as you control a Garruk planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PREDATORY_WURM, "Predatory Wurm", "{3}{G}", &["Wurm"], 4, 4)
        .with_keywords(&[Vigilance])
        .with_ability(self_static(
            you_control_one(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Garruk")
                    .you_control(),
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ))
}
