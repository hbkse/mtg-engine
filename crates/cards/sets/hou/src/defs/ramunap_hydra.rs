use crate::helpers::*;
use crate::ids::RAMUNAP_HYDRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ramunap Hydra: Reach, vigilance, trample
// This creature gets +1/+1 as long as you control a Desert.
// This creature gets +1/+1 as long as there is a Desert card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMUNAP_HYDRA,
        "Ramunap Hydra",
        "{3}{G}",
        &["Snake", "Hydra"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance, Keyword::Trample])
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Desert").you_control(), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Desert"),
            ),
            n: 1,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
