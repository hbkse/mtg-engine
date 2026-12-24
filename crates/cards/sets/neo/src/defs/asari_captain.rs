use crate::helpers::*;
use crate::ids::ASARI_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Asari Captain: Haste
// Whenever a Samurai or Warrior you control attacks alone, it gets +1/+0 until end of turn for each Samurai or Warrior you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASARI_CAPTAIN,
        "Asari Captain",
        "{3}{R}{W}",
        &["Human", "Samurai"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        // Rule 506.5.
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![],
            Effect::Pump {
                what: Objects::Triggering,
                power: count(samurai_or_warrior_you_control()),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, it gets +1/+0 until end of turn for each Samurai or Warrior you control."),
    )
}
