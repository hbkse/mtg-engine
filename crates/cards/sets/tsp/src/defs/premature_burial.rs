use crate::ids::PREMATURE_BURIAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Premature Burial: Destroy target nonblack creature that entered since your last turn ended.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PREMATURE_BURIAL, "Premature Burial", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_color(Color::Black)
                .with(Predicate::EventsThisTurn {
                    event: Box::new(EventFilter::new(EventKind::Entered)),
                    role: EventRole::Object,
                    min: 1,
                    max: None,
                    window: Window::SinceYourLastTurn,
                }),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
