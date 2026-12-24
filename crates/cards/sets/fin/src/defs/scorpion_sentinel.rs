use crate::helpers::*;
use crate::ids::SCORPION_SENTINEL;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Scorpion Sentinel: As long as you control seven or more lands, this creature gets +3/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORPION_SENTINEL,
        "Scorpion Sentinel",
        "{1}{U}",
        &["Robot", "Scorpion"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            7,
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
}
