use crate::helpers::*;
use crate::ids::TEMUR_WAR_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Temur War Shaman: When this creature enters, manifest the top card of your library. (Put that card onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// Whenever a permanent you control is turned face up, if it's a creature, you may have it fight target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMUR_WAR_SHAMAN, "Temur War Shaman", "{4}{G}{G}", &["Human", "Shaman"], 4, 5)
    .with_ability(
        Ability::when_enters(Effect::manifest_top(1))
            .with_text("When this creature enters, manifest the top card of your library."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(creatures_you_control())),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Optional {
                effect: Box::new(Effect::Fight { a: Objects::Triggering, b: Objects::Target(0) }),
            },
        )
        .with_text("Whenever a permanent you control is turned face up, if it's a creature, you may have it fight target creature you don't control."),
    )
}
