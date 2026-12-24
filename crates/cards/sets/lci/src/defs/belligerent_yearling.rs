use crate::ids::BELLIGERENT_YEARLING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Belligerent Yearling: Trample
// Whenever another Dinosaur you control enters, you may have this creature's base power become equal to that creature's power until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLIGERENT_YEARLING,
        "Belligerent Yearling",
        "{1}{R}",
        &["Dinosaur"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        // Rule 613.4b: only the base power.
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Dinosaur").you_control().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::set_base_power(
                    Objects::This,
                    Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                    true,
                )),
            },
        )
        .with_text("Whenever another Dinosaur you control enters, you may have this creature's base power become equal to that creature's power until end of turn."),
    )
}
