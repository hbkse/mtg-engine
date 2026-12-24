use crate::ids::HONORED_CROP_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Honored Crop-Captain: Whenever this creature attacks, other attacking creatures get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HONORED_CROP_CAPTAIN, "Honored Crop-Captain", "{R}{W}", &["Human", "Warrior"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump { what: Objects::Matching(ObjectFilter::creature().attacking().other()), power: Amount::Fixed(1), toughness: Amount::Fixed(0) },
        )
        .with_text("Whenever this creature attacks, other attacking creatures get +1/+0 until end of turn."),
    )
}
