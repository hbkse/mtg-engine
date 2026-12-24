use crate::helpers::*;
use crate::ids::SERVO_SCHEMATIC;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Servo Schematic: When this artifact enters or is put into a graveyard from the battlefield, create a 1/1 colorless Servo artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SERVO_SCHEMATIC, "Servo Schematic", "{2}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            ]),
            vec![],
            Effect::create_tokens(token("aer", token_ids::SERVO), 1),
        )
        .with_text("When this artifact enters or is put into a graveyard from the battlefield, create a 1/1 colorless Servo artifact creature token."),
    )
}
