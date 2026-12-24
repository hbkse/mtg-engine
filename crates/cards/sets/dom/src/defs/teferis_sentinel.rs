use crate::helpers::*;
use crate::ids::TEFERIS_SENTINEL;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Teferi's Sentinel: As long as you control a Teferi planeswalker, this creature gets +4/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEFERIS_SENTINEL,
        "Teferi's Sentinel",
        "{5}",
        &["Golem"],
        2,
        6,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Teferi")
                .you_control(),
            1,
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(0),
        },
    ))
}
