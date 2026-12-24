use crate::helpers::*;
use crate::ids::BAYOU_GROFF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Bayou Groff: As an additional cost to cast this spell, sacrifice a creature or pay {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAYOU_GROFF,
        "Bayou Groff",
        "{1}{G}",
        &["Plant", "Dog"],
        5,
        4,
    )
    .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
        filter: creatures_you_control(),
        mana: cost("{3}"),
    }))
}
