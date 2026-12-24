use crate::helpers::*;
use crate::ids::ANOTHER_ROUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Another Round: Exile any number of creatures you control, then return them to the battlefield under their owner's control. Then repeat this process X more times.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANOTHER_ROUND, "Another Round", "{X}{X}{2}{W}").spell(
        vec![],
        // Rule 608.2c: the process happens once, then X more times, each time
        // with a fresh choice of creatures.
        Effect::Repeat {
            times: Amount::Plus(Box::new(Amount::X), 1),
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: creatures_you_control(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ])),
        },
    )
}
