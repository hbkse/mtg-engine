use crate::helpers::*;
use crate::ids::KINSBAILE_ASPIRANT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kinsbaile Aspirant: As an additional cost to cast this spell, behold a Kithkin or pay {2}. (To behold a Kithkin, choose a Kithkin you control or reveal a Kithkin card from your hand.)
// Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSBAILE_ASPIRANT,
        "Kinsbaile Aspirant",
        "{W}",
        &["Kithkin", "Citizen"],
        2,
        1,
    )
    .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
        filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Kithkin"),
        mana: cost("{2}"),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another creature you control enters, this creature gets +1/+1 until end of turn."),
    )
}
