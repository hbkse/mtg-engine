use crate::helpers::*;
use crate::ids::GALECASTER_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Galecaster Colossus: Tap an untapped Wizard you control: Return target nonland permanent you don't control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALECASTER_COLOSSUS,
        "Galecaster Colossus",
        "{5}{U}{U}",
        &["Giant", "Wizard"],
        5,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .subtype("Wizard")
                    .you_control()
                    .tapped(false),
                1,
            )],
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Tap an untapped Wizard you control: Return target nonland permanent you don't control to its owner's hand."),
    )
}
