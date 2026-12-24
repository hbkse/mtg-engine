use crate::helpers::*;
use crate::ids::AURIOK_CHAMPION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Auriok Champion: Protection from black and from red
// Whenever another creature enters, you may gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURIOK_CHAMPION,
        "Auriok Champion",
        "{W}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(protection_from(Color::Black))
    .with_ability(protection_from(Color::Red))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(1)),
            },
        )
        .with_text("Whenever another creature enters, you may gain 1 life."),
    )
}
