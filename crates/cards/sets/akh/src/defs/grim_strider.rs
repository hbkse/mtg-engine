use crate::helpers::*;
use crate::ids::GRIM_STRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grim Strider: This creature gets -1/-1 for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIM_STRIDER, "Grim Strider", "{3}{B}", &["Horror"], 6, 6)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Scaled(Box::new(count(ObjectFilter::card_in_hand().you_own())), -1),
            toughness: Amount::Scaled(Box::new(count(ObjectFilter::card_in_hand().you_own())), -1),
        }))
}
