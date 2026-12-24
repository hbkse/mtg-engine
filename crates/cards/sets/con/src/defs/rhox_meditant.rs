use crate::helpers::*;
use crate::ids::RHOX_MEDITANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Rhox Meditant: When this creature enters, if you control a green permanent, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_MEDITANT,
        "Rhox Meditant",
        "{3}{W}",
        &["Rhino", "Monk"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(ObjectFilter::permanent().color(Color::Green)),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature enters, if you control a green permanent, draw a card."),
    )
}
