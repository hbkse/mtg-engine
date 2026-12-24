use crate::helpers::*;
use crate::ids::DINOSAURS_ON_A_SPACESHIP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dinosaurs on a Spaceship: Vigilance, trample
// Other Dinosaurs you control get +1/+1 and have vigilance and trample.
// Suspend 4—{3}{R}{W}
// Whenever a time counter is removed from this card while it's exiled, create a 2/2 red and white Dinosaur creature token with flying and haste.
pub fn card() -> CardDefinition {
    let others = || {
        ObjectFilter::permanent()
            .subtype("Dinosaur")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        DINOSAURS_ON_A_SPACESHIP,
        "Dinosaurs on a Spaceship",
        "{4}{R}{W}",
        &["Dinosaur"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(Ability::anthem(others(), 1, 1))
    .with_ability(Ability::grant(others(), Keyword::Vigilance))
    .with_ability(Ability::grant(others(), Keyword::Trample))
    .suspend(4, "{3}{R}{W}")
    .with_ability(
        Ability::triggered_in_exile(
            Trigger::a_counter_removed(ObjectFilter::card_in_exile().this(), CounterKind::time()),
            None,
            vec![],
            Effect::create_tokens(token("who", token_ids::DINOSAUR_2_2_WHITE_RED), 1),
        )
        .with_text("Whenever a time counter is removed from this card while it's exiled, create a 2/2 red and white Dinosaur creature token with flying and haste."),
    )
}
