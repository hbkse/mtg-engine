use crate::helpers::*;
use crate::ids::FERVENT_CHARGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fervent Charge: Whenever a creature you control attacks, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FERVENT_CHARGE, "Fervent Charge", "{1}{R}{W}{B}").with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control()),
            vec![],
            Effect::pump(Objects::Triggering, 2, 2),
        )
        .with_text("Whenever a creature you control attacks, it gets +2/+2 until end of turn."),
    )
}
