use crate::helpers::*;
use crate::ids::WARDEN_OF_THE_BEYOND;
use mtg_engine_core::ability::{Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Warden of the Beyond: Vigilance (Attacking doesn't cause this creature to tap.)
// This creature gets +2/+2 as long as an opponent owns a card in exile.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARDEN_OF_THE_BEYOND,
        "Warden of the Beyond",
        "{2}{W}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_exile().owned_by(ControllerFilter::Opponent)),
            n: 1,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
